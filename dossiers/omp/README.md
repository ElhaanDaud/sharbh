# OMP / Oh-My-Pi (`can1357/oh-my-pi`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [can1357/oh-my-pi](https://github.com/can1357/oh-my-pi)
* **Access & License:** Open-source, **MIT** (`cargo-deny` enforced)
* **Language / Stack:** ~80k LOC **Rust** core + TypeScript / **Bun** harness (Stencil Labs; evolved from Mario Zechner's `Pi` framework); 60+ LLM providers
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OMP / Oh-My-Pi** (`can1357/oh-my-pi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `can1357/oh-my-pi` | SPDX `MIT` | release `v19.8.6` | stars `41,630` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary terminal coding agent wrapping `~80k` LOC Rust core + TypeScript/Bun harness. |
| **TUI** | Full | Batteries-included terminal IDE with `31+` built-in tools and subagent worktrees. |
| **Desktop GUI** | None | Terminal-first IDE; no standalone desktop GUI ships. |
| **IDE** | Partial | Integrates LSP semantic edits, DAP debugging (`dlv`, `debugpy`, `lldb-dap`), and browser tools inside TUI. |
| **Web** | None | Terminal workflow only. |
| **Mobile** | None | No native mobile app ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV display surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Content-hash edits (`hashline`):** Emits short line hashes on reads so edits fail closed if concurrent writes mutate target files.
* **Multi-provider catalog:** Routes across `60+` LLM providers with `cargo-deny` enforcing `MIT` compliance in the Rust workspace.
* **Memory backends:** Connects optional external memory engines such as `Hindsight` alongside persistent Python and Bun kernels.

---

## Core Concepts and Technical Mechanisms

### Hash-Anchored Edits (`hashline`)
* **Content-hash line anchors (`hashline`):** Emits short content hashes beside file lines during reads so edits target `hashline` anchors instead of fragile line numbers.
* **Fail-closed concurrency guard:** Rejects stale `hashline` patches when concurrent disk writes alter target lines, which cuts edit output tokens by up to `~61%`.
* **Hybrid `Rust` and `Bun` split:** Combines an `~80k` LOC `Rust` core with an outer `TypeScript` and `Bun` harness built from the `Pi` framework.

### Integrated LSP and DAP Tooling
* **Semantic `LSP` symbol refactors:** Wires `LSP` navigation, references, diagnostics, and `workspace/willRenameFiles` operations directly into edits across re-exports and aliased imports.
* **Live `DAP` debugger attachment:** Connects `DAP` adapters such as `dlv`, `debugpy`, and `lldb-dap` (or `lldb`) to set breakpoints, step execution, and inspect stack frames.
* **Built-in `31+` tool surface:** Bundles file, search, compiler, and browser tools directly inside the `CLI` and `TUI` terminal IDE.

### Subagents and Persistent Execution Kernels
* **Isolated `Git` worktree subagents:** Spawns parallel subagents inside separate `Git` worktrees that return schema-validated outputs to the parent loop.
* **Stateful `Python` and `Bun` kernels:** Maintains persistent `Python` and `Bun` execution kernels that invoke agent tools across turns via cross-`FFI` callbacks.
* **Multi-provider and `Hindsight` memory:** Routes across `60+` LLM providers and integrates optional `Hindsight` memory engines for cross-turn state.
* **Automated `cargo-deny` compliance:** Enforces strict `MIT` dependency rules across the `Rust` workspace with `cargo-deny`.

```mermaid
flowchart LR
    Tui["OMP TUI (TS / Bun Harness)"] --> Core["~80k LOC Rust Core (MIT)"]
    Core --> Hash["hashline Content-Hash Edits"]
    Core --> Lsp["LSP (workspace/willRenameFiles)"]
    Core --> Dap["DAP (dlv / debugpy / lldb-dap)"]
    Core --> Sub["Worktree Subagents + Python / Bun Kernels"]
```

---

## Release Notes and Feature Evolution

* **`v19.8.6` (`pushed 2026-12-20`, `41,511` stars, `MIT`):** Evolved Mario Zechner's `Pi` into a batteries-included terminal IDE combining `~80k` LOC Rust core, `60+` LLM providers, `31+` built-in tools, `hashline` edits, LSP/DAP tooling, and `Hindsight` memory.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Mechanism / Tool | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Edit format** | `hashline` content-hash anchors | Fails closed on concurrent file writes (`~61%` token cut) | `BufferRev` / CAS edits (`srx-agent`) |
| **LSP tools** | `workspace/willRenameFiles`, diagnostics | Semantic rename and reference updates | LRU-evicted `srx-index` LSP |
| **DAP adapters** | `dlv`, `debugpy`, `lldb-dap` | Breakpoints, stack frames, variable eval | Central `srx-index` DAP |
| **Subagent & kernels** | Worktree subagents + Python/Bun kernels | Schema-validated results; persistent REPL state | Sandboxed `WASI 0.3` / `psychoscript` |
| **License check** | `cargo-deny` | Enforces `MIT` Rust workspace compliance | Sharbh `deny.toml` allowlist |

---

## Developer Workflow Analysis

1. **Launch and read:** Developer starts OMP TUI; file reads attach compact `hashline` content hashes to each line.
2. **Fail-closed edit and rename:** Agent patches lines by content hash and runs LSP `workspace/willRenameFiles` to propagate imports cleanly.
3. **Live debugging:** On hangs or segfaults, agent attaches `dlv`, `debugpy`, or `lldb-dap` to inspect stack frames and variables.
4. **Parallel subagents:** Parent delegates subtasks into isolated Git worktrees and collects schema-validated results.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `41,511` GitHub stars (`can1357/oh-my-pi`, release `v19.8.6`, pushed `2026-12-20`).
* **Edit output savings:** Reported `hashline` benchmarks cut edit output token volume by up to `~61%`; exact Sharbh head-to-head idle RSS vs. `<40 MB` `srx-agent` remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Persistent kernel blast radius:** Stateful Python/Bun kernels with tool callbacks expand prompt-injection risk without OS sandboxing and `Cedar` policies.
* **RAM pressure (pain point):** Per-worktree LSP/DAP servers (`400 MB`–`2 GB` each) saturate 16 GB laptops without centralized LRU eviction.
* **Hybrid runtime weight (pain point):** Keeping orchestration in Bun/TS beside an `80k` LOC Rust core adds cross-FFI and GC overhead.

---

## Architectural Trade-offs and Limitations

* **Hybrid TS/Bun + Rust split:** Keeping the outer agent loop and tool host in TypeScript on Bun retains JS runtime memory overhead, cross-FFI serialization, and Bun toolchain coupling alongside the `~80k` LOC Rust core.
* **LSP/DAP RAM pressure under parallel worktrees:** Launching full language servers (400 MB–2 GB each) and debug adapters per subagent worktree quickly saturates 16 GB laptops without a centralized LRU/Resource Lease Broker.
* **Unconfined persistent kernels:** Persistent stateful kernels with direct callback access expand the blast radius of prompt injection unless tightly boxed inside OS namespaces/microVMs and `Cedar` capability policies.
* **Single-agent harness scope:** Lacks a unified desktop/TUI IDE shell, Task DAG IR, sequential Refinery merge queue, Git 3.0 `ChangeId` provenance, and blind holdout `srx-oracle`.

---

## SWOT Analysis

* **Strengths:** Content-hash `hashline` edits (`~61%` token cut), LSP semantic renames (`workspace/willRenameFiles`), DAP hooks (`dlv`, `debugpy`, `lldb-dap`), `60+` providers, `cargo-deny` `MIT` enforcement, and `41,511` stars (`v19.8.6`).
* **Weaknesses:** Hybrid `TypeScript`/`Bun` outer harness over `~80k` LOC Rust core; per-worktree LSP/DAP RAM bloat (`400 MB`–`2 GB`); unconfined persistent Python/Bun kernels.
* **Opportunities:** Reimplements `hashline` CAS edits, pooled LSP/DAP eviction, and confined `WASI 0.3` `PTC` natively in pure Rust ([ADR-0004](../../adr/0004-buffer.md), [ADR-0006](../../adr/0006-transport.md), [ADR-0007](../../adr/0007-sandbox.md)).
* **Threats:** Unbounded persistent kernels with tool callbacks widen prompt-injection blast radius on developer laptops.

---

## Competitive Positioning and TCO

| Dimension | OMP (`v19.8.6`) | Sharbh `srx-agent` + `srx-index` |
| --- | --- | --- |
| Primary license | `MIT` (`cargo-deny`) | Clean-room `MIT` core |
| Idle footprint | Hybrid `Bun` + `80k` LOC Rust + LSPs | Target `<40 MB` `srx-agent`, `<30 MB` `srx-index` |
| Edit integrity | `hashline` content-hash anchors | `BufferRev` / CAS edits (`ADR-0004`) |
| LSP/DAP scaling | Per-worktree server copies | Pooled LRU eviction + Lease Broker |
| Script execution | Persistent Python / Bun kernels | `WASI 0.3` + `fuel` caps (`ADR-0007`) |
| ADE unification | CLI + TUI only | All 6 surfaces + Refinery + oracle |

* **Operational TCO:** Dropping the `Bun` harness and pooling heavy LSP/DAP servers prevents 16 GB laptop saturation during parallel worktree runs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Compiler-grounded engineer:** Wants hash-anchored edits, LSP `workspace/willRenameFiles`, and DAP breakpoints inside one agent loop.
* **Parallel swarm team:** Wants subagent worktrees without spawning duplicate `2 GB` language servers per branch.
* **Security engineer:** Wants `WASI 0.3` capability caps instead of ambient persistent Python/Bun kernels.
* **Switching costs:** Low; teams migrating off `omp` keep `MIT` Rust speed, `hashline` edit semantics, and LSP/DAP parity with zero `Bun` lock-in.

---

## STRIDE Threat Model

| Category | Risk in OMP (`v19.8.6`) | Mitigation in Sharbh (`srx-agent` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stale concurrent edit overwrites wrong lines | Content-hash `BufferRev` / CAS fail-closed edits |
| **Tampering** | Prompt injection drives persistent kernel callbacks | Confined `WASI 0.3` + `Cedar` policy gate |
| **Repudiation** | Unaudited stateful REPL side effects | Log confined tool calls in `srx-audit.db` |
| **Information Disclosure** | Ambient kernel reads host credentials | OS sandbox isolation + secret scrubbing |
| **Denial of Service** | Per-worktree LSP/DAP exhausts 16 GB RAM | Pooled LRU eviction + Resource Lease Broker |
| **Elevation of Privilege** | Persistent Python/Bun kernel runs host ops | `fuel`/memory caps + default-deny WIT caps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Parallel LSP/DAP OOM | Laptop thrashing or crash | High | `srx diag top` memory alert | Central LRU broker inside `srx-index` |
| Concurrent edit race | Corrupts target file patch | Medium | `hashline` / `BufferRev` mismatch | Fail-closed CAS edit retry |
| Kernel callback hijack | Arbitrary tool execution | High | `Cedar` deny / taint alert | Replace ambient kernels with `WASI 0.3` |
| `Bun`/Rust FFI churn | Upgrade regressions | Low | Cross-runtime test fail | 100% pure-Rust `srx-agent` (`ADR-0006`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first engineers, compiler-grounded builders, and parallel-worktree users that want LSP semantic edits, DAP breakpoints, and `hashline` reliability inside one CLI and TUI. |
| **Positioning & Messaging** | Markets `OMP` (`v19.8.6`, `41,630` stars) as a batteries-included terminal IDE. It combines an `~80k` LOC Rust core, `60+` providers, `31+` tools, `hashline` (`~61%` token cut), LSP/DAP, and `Hindsight`. |
| **Distribution & Acquisition Channels** | Distributed through `can1357/oh-my-pi` GitHub (`41,630` stars), Stencil Labs community channels, `Pi` framework lineage, and `Bun`/npm package installs. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` (`cargo-deny` enforced) at `$0`; commercial monetization is `None` (`Undisclosed`), while user TCO stems from external LLM API spend across `60+` providers. |
| **Sales Motion & Adoption Loop** | Bottom-up CLI and TUI adoption relies on `hashline` savings, `workspace/willRenameFiles` refactors, and `dlv`/`debugpy`/`lldb-dap` hooks. Desktop, Web, and Mobile UIs are absent. |
| **Ecosystem, Partnerships & Moats** | Mario Zechner's `Pi` lineage, `~80k` LOC `MIT` Rust core, `hashline` fail-closed edit format, and `60+` provider adapters build strong developer retention. |
| **Retention, Expansion & Risks** | Hybrid `TypeScript`/`Bun` FFI overhead, `400 MB`–`2 GB` per-worktree LSP/DAP RAM saturation on `16 GB` laptops, and unconfined Python or Bun kernels limit safe team scale. |

### Sharbh Counter-GTM Playbook

* **16 GB RAM & kernel-confinement displacement wedge:** Target `OMP` teams slowed by `400 MB`–`2 GB` per-worktree LSP/DAP memory spikes, hybrid `Bun`/Rust FFI churn, or ambient Python and Bun kernel injection risk.
* **Pure-Rust parity migration path:** Reimplement `hashline` semantics via `BufferRev` CAS edits (`ADR-0004`) and pool LSP/DAP inside LRU-evicted `srx-index` (`<30 MB` idle, `srx diag top`). Replace ambient REPL kernels with `WASI 0.3` (`wasmtime 48.0` LTS, `fuel` caps, `psychoscript`) plus `<40 MB` `srx-agent`, `Refinery`, and `srx-oracle` (`ADR-0006`, `ADR-0007`).
* **Crisp counter-messaging:** Present `OMP` as an `80k` LOC Rust core saddled with a `Bun` outer loop. `MIT` Sharbh drops JS completely and brings compiler-grounded edits to all six surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* **Hash-anchored edits** cut output tokens and stop malformed-diff retries while failing closed against stale concurrent writes.
* First-class **LSP** semantic editing and **DAP** live debugging move coding agents from blind text manipulation to compiler- and runtime-grounded engineering.

### How Sharbh Outperforms or Uses It
* **100% pure-Rust implementation with zero TS/Bun runtime:** Reimplements hash-anchored edits (`BufferRev` / content-hash CAS), LSP semantic edit tools, and DAP debugging hooks natively inside `srx-agent` and `srx-index` — eliminating the hybrid Bun/TS split and keeping idle `srx-agent` RSS under `<40 MB` ([ADR-0004](../../adr/0004-buffer.md), [ADR-0006](../../adr/0006-transport.md)).
* **LRU-bounded LSP/DAP + Resource Lease Broker:** Manages heavy per-worktree language servers and debuggers centrally inside `srx-index` (`<30 MB` idle, explicit LRU eviction and memory accounting in `srx diag top`) instead of duplicating unbounded LSP/DAP trees across subagents.
* **Sandboxed PTC replacing ambient persistent kernels:** Offers multi-step tool chaining inside confined `psychoscript` / `WASI 0.3` (`wasmtime 48.0` LTS, `fuel`/memory caps, default-deny WIT) and OS-isolated `srx-sandbox` processes behind `Cedar` policies and `TrustRank × ActionRisk` memory non-amplification ([ADR-0007](../../adr/0007-sandbox.md)).
* **Full ADE integration:** Shares the same `ropey` + Tree-sitter + SCIP index, `srx-pty` terminal daemon, Task DAG IR, **Refinery** merge queue, and `srx-oracle` blind holdouts across both interactive editing and autonomous waves.

### Structural Weaknesses Sharbh Refuses to Inherit
* Carrying a Bun/TypeScript orchestration runtime in front of an 80k LOC Rust core.
* Spawning unmanaged per-worktree LSP/DAP processes with no host-wide RAM/LRU broker.
* Ambient-privilege persistent REPL kernels lacking `fuel`/memory limits, `Cedar` deny-wins policies, or OS egress tiers.

---

## Primary Sources

* [can1357/oh-my-pi GitHub Repository](https://github.com/can1357/oh-my-pi)
* [OMP Releases (`v19.8.6`)](https://github.com/can1357/oh-my-pi/releases)
* [MIT License text](https://opensource.org/license/mit)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 18.2, 19)
* [Pi Dossier](../pi/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
