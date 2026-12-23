# Pi (`earendil-works/pi`, formerly `badlogic/pi-mono`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [earendil-works/pi](https://github.com/earendil-works/pi)
* **Access & License:** Open-source, **MIT** (`pi.dev`)
* **Language / Stack:** **TypeScript / Node.js** (Bun compatible), npm workspace monorepo (`pi-ai`, `pi-agent-core`, `pi-tui`, `pi-web-ui`, `pi-coding-agent`)
* **Sharbh Verdict:** **Supersede** *(clean-room deliver `<1k`-token minimal mode, branchable session trees, and cache-safe compaction in pure Rust; optional `pi-acp` escape hatch)*
* **Source Entry:** **Pi** (`earendil-works/pi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `earendil-works/pi` | SPDX `MIT` | release `v1.10.0` | stars `127,972` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary runtime (`@earendil-works/pi-coding-agent`) with headless `--mode rpc` JSON-line stdio mode. |
| **TUI** | Full | Interactive terminal workspace (`pi-tui`) with `/tree` and `/fork` branchable session navigation. |
| **Desktop GUI** | Indirect | Community-built `pi-gui` adds an open-source desktop wrapper for worktrees outside core. |
| **IDE** | Indirect | Bridges to ACP-capable editors via community `pi-acp` wrapping `--mode rpc`. |
| **Web** | Partial | Ships `pi-web-ui` package and community `pi-web` browser interfaces. |
| **Mobile** | None | No official native mobile client ships. |
| **Tablet** | None | Browser-only via community web UIs. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Headless RPC bridge (`--mode rpc`):** Emits newline-delimited JSON RPC frames over stdio, consumed by `pi-acp` and external orchestrators.
* **Branchable session commands (`/tree`, `/fork`):** Navigates and forks append-only JSONL DAG transcripts without discarding earlier attempts.
* **Extension loader (`pi install`):** Installs npm/git packs adding MCP, Codemode, virtual models, cache warming, sandboxes (for example Gondolin microVMs), or hash-anchored edits (`pi-hashline-edit-pro`).
* **Oh My Pi (`omp`) fork:** Community fork by Can Bölük turns minimalist Pi into a batteries-included terminal IDE with LSP, debugger, browser, Python kernel, subagents, and multi-model role fallback chains.

---

## Core Concepts and Technical Mechanisms

* **Minimalist prompt and four tools:** Ships an under-`1k`-token system prompt with `read`, `write`, `edit`, and `bash` to preserve context space.
* **Modular npm workspace packages:** Splits the `MIT` monorepo across `pi-ai`, `pi-agent-core`, `pi-tui`, `pi-web-ui`, and `pi-coding-agent` (`@earendil-works/pi-coding-agent`).
* **Multi-provider wire normalizer (`pi-ai`):** Abstracts `OpenAI Completions`, `OpenAI Responses`, `Anthropic Messages`, and `Google GenAI` behind one provider interface.
* **Headless `--mode rpc` stdio bridge:** Emits newline-delimited JSON RPC frames over `stdio` so external orchestrators and `pi-acp` drive headless runs.
* **Branchable `JSONL` session `DAG`:** Appends conversation turns as linked tree nodes so `/tree` and `/fork` navigate or split trajectories cleanly.
* **Cache-safe `CompactionEntry` summaries:** Sets `cacheRetention: "none"` on transient summary calls so compaction never evicts hot provider prompt caches.
* **Minimal core boundaries:** Omits built-in subagents, plan mode, permission prompts, `MCP`, and OS sandboxes from core `pi-agent-core`.
* **Extension loader (`pi install`):** Installs third-party npm and git packs such as `pi-hashline-edit-pro` and Gondolin microVMs via `pi install`.
* **Node.js and Bun runtime host:** Runs on `Node.js` or `Bun` rather than a static binary and omits `LSP` clients from core.
* **Community wrappers and `omp` fork:** Integrates with `pi-gui` and `pi-web` wrappers while the `omp` fork adds a full terminal IDE layer.
* **Repository lineage:** Transitioned from `badlogic/pi-mono` to `earendil-works/pi` and keeps `v1.10.0` releases under `pi.dev`.

```mermaid
flowchart LR
    User["TUI (/tree, /fork) or --mode rpc"] --> Core["pi-agent-core (4 Core Tools)"]
    Core --> Prompt["Minimal Under-1k-Token Prompt"]
    Core --> Ai["pi-ai (4 Provider Wire Formats)"]
    Core --> Log["JSONL Session DAG Tree"]
    Core --> Comp["CompactionEntry (cacheRetention none)"]
    Core -. "pi install (npm)" .-> Ext["Community Extensions / MCP / Sandboxes"]
```

---

## Release Notes and Feature Evolution

* **Rename and monorepo split (`earendil-works/pi`, formerly `badlogic/pi-mono`):** Organized npm workspace into `pi-ai`, `pi-agent-core`, `pi-tui`, `pi-web-ui`, and `pi-coding-agent` under `MIT`.
* **`v1.10.0` (`pushed 2026-12-20`, `127,827` stars):** Maintains the under-`1k`-token minimal prompt, headless `--mode rpc` JSON-line stdio bridge, branchable JSONL session trees (`/tree`, `/fork`), and cache-safe `CompactionEntry` (`cacheRetention: "none"`).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Command / Package | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Core tool baseline** | `read`, `write`, `edit`, `bash` | Under-`1k`-token system prompt preserving context | Opt-in lean `srx-agent` profile |
| **Headless RPC** | `--mode rpc` | Newline-delimited JSON RPC over stdio (consumed by `pi-acp`) | `srx-proto` binary IPC |
| **Session DAG** | `/tree`, `/fork` | Navigates and branches append-only JSONL DAG transcripts | `HolisticCheckpoint` + `ChangeId` fork |
| **Cache-safe compact** | `CompactionEntry` `cacheRetention: "none"` | Prevents transient summaries from evicting prompt caches | Default non-caching compact marker |
| **Extension packs** | `pi install` | Adds npm/git packs (`pi-hashline-edit-pro`, MCP, Gondolin microVMs) | `WASI 0.3` + `sigstore` extensions |
| **Wire normalizer** | `pi-ai` | OpenAI Completions/Responses, Anthropic Messages, Google GenAI | `srx-llm` unified provider trait |

---

## Developer Workflow Analysis

1. **Minimal session start:** Developer launches `pi` with four core tools and a compact prompt to keep context free for large code dumps or local models.
2. **Branchable exploration:** Developer types `/tree` or `/fork` to test alternate fixes along separate JSONL DAG branches without losing earlier attempts.
3. **Cache-safe compaction:** Long sessions run `CompactionEntry` with `cacheRetention: "none"` so summarization never pollutes hot prompt caches.
4. **Optional extension or RPC hosting:** Teams add packs via `pi install` (or adopt the `omp` fork) and bridge editors through `--mode rpc` and `pi-acp`.

---

## Empirical Metrics and Benchmarks

* **Adoption and release velocity:** `127,827` GitHub stars (`earendil-works/pi`, release `v1.10.0`, pushed `2026-12-20`).
* **Baseline prompt overhead:** Advertises `<1,000` system-prompt tokens compared to multi-kilotoken prompts in commercial CLI harnesses.
* **Idle RSS vs. `srx-agent`:** Node.js/Bun runtime memory overhead against Sharbh's `<40 MB` pure-Rust target remains `Unmeasured` inside standardized harnesses.

---

## Security Posture, CVEs, and User Pain Points

* **Security delegated to third-party npm packages:** Leaving OS sandboxing, MCP authorization, and permission gates to community extensions produces uneven audit coverage and fail-open defaults.
* **No default sandbox:** Running `bash` out of the box executes with host user privileges unless the user installs an external isolation pack.
* **Node.js supply-chain surface:** Extending via `pi install` pulls arbitrary TypeScript/JavaScript dependencies without built-in Sigstore attestation or WASI capability limits.
* **Basic default edit format:** Ships simple string replacement editing unless users add third-party extensions such as `pi-hashline-edit-pro`.
* **Fragmented ecosystem (`pi` vs. `omp`):** Users split between ultra-lean vanilla Pi and heavily modified `omp` forks with divergent tooling, memory backends, and defaults.

---

## Architectural Trade-offs and Limitations

* **Node.js/Bun runtime requirement:** Complicates single-binary static distribution and increases baseline idle memory versus pure Rust.
* **No unified ADE primitives:** Lacks native copy-on-write worktrees, Tree-sitter/SCIP indexing, Task DAG IR, sequential Refinery merge queues, and blind holdout oracles.
* **Disconnected session forks:** Branching a JSONL conversation tree does not automatically branch the Git worktree or database snapshot.

---

## SWOT Analysis

* **Strengths:** Lean `<1k`-token prompt and 4 core tools, clean 4-protocol `pi-ai` normalizer, branchable JSONL session trees (`/tree`, `/fork`), cache-safe compaction (`cacheRetention: "none"`), `MIT`, and `127,827` stars (`v1.10.0`).
* **Weaknesses:** Security delegated to third-party `npm` packs; zero default OS sandbox; `Node.js`/Bun runtime tax; session forks disconnected from Git worktrees.
* **Opportunities:** Delivers the lean `<1k`-token profile and cache-safe compaction inside `<40 MB` pure Rust while keeping security immutable in `srxd` (`ADR-0006`, `ADR-0007`).
* **Threats:** Ecosystem split between vanilla `pi` and heavily modified `omp` forks increases extension drift and uneven audit coverage.

---

## Competitive Positioning and TCO

| Dimension | Pi (`v1.10.0`) | Sharbh `srx-agent` Minimal Profile |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Idle footprint | `Node.js` / Bun runtime (`unmeasured`) | Target `<40 MB` pure Rust |
| Base system prompt | `<1,000` tokens (4 tools) | Opt-in lean 4-tool profile |
| OS sandbox default | None (external `npm` pack) | Immutable `Landlock` / `Seatbelt` / `Cedar` |
| Session branching | JSONL DAG only (`/tree`, `/fork`) | Atomic `HolisticCheckpoint` + `ChangeId` |
| Extension trust | Unattested `npm`/`git` packs | `sigstore`-verified `WASI 0.3` |

* **Operational TCO:** Shipping immutable core sandboxing removes the time spent auditing and assembling third-party security packs on each team machine.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Local-model engineer:** Wants a minimal `<1k`-token prompt so scarce context windows stay available for code dumps.
* **Exploratory developer:** Wants `/tree` and `/fork` branching plus cache-safe compaction that preserves hot prompt caches.
* **Security team:** Wants default-on OS sandboxing instead of relying on community `npm` extensions.
* **Switching costs:** Low; teams preserve lean 4-tool ergonomics (plus optional `pi-acp` interop) during migration into pure-Rust `srx-agent`.

---

## STRIDE Threat Model

| Category | Risk in Pi (`v1.10.0`) | Mitigation in Sharbh (`srx-agent` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Malicious `pi install` pack masquerades as helper | `sigstore`-verified `WASI 0.3` extensions |
| **Tampering** | Forked chat diverges from mutated working tree | Bind `/fork` atomically to CoW worktree + `ChangeId` |
| **Repudiation** | Unaudited `bash` runs with host user rights | Log confined tool calls in `srx-audit.db` |
| **Information Disclosure** | Default `bash` reads host SSH/cloud creds | Default-on `srx-sandbox` + `Cedar` deny rules |
| **Denial of Service** | Unbounded compaction evicts hot KV cache | Default `cacheRetention: "none"` marker |
| **Elevation of Privilege** | Community `npm` pack holds ambient Node rights | WASI capability limits + immutable core policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Missing external sandbox pack | `bash` runs unconfined on host | High | Sandbox preflight warning | Ship immutable default-on `srx-sandbox` |
| Malicious `npm` extension | Supply-chain compromise | High | Missing attestation | Gate extensions via `sigstore` + `WASI 0.3` |
| Chat fork desyncs from code | Wrong diff applied on branch | Medium | Worktree hash mismatch | Tie `/fork` to `HolisticCheckpoint` manifest |
| String-replace edit mismatch | Failed patch loops | Low | Edit match error | Escalate to hash-anchored edits |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first engineers, local-model tinkerers, and toolsmiths who want `<1,000` system-prompt tokens for maximum code context. Security buyers hesitate because OS sandboxes and permissions depend on community `npm` packs. |
| **Positioning & Messaging** | Positions as a minimalist, extensible `MIT` agent kernel with 4 core tools (`read`, `write`, `edit`, `bash`), `/tree` and `/fork` JSONL sessions, and cache-safe compaction. Contrasts sharply against multi-kilotoken commercial agent harnesses. |
| **Distribution & Acquisition Channels** | Achieves massive viral reach on GitHub (`127,972` stars at `v1.10.0`), `pi.dev`, and npm (`@earendil-works/pi-coding-agent`). Community `pi install` packs, `omp` forks, and `--mode rpc` bridges (`pi-acp`, `pi-gui`) extend distribution. |
| **Pricing, Packaging & Monetization** | Pure `MIT` open-source packages (`$0`) across npm workspaces (`pi-ai`, `pi-agent-core`, `pi-tui`, `pi-web-ui`, `pi-coding-agent`) with `BYOK` model billing. Commercial monetization or vendor revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Instant npm or Bun CLI install, followed by `/tree` exploration and custom pack setup via `pi install`. Teams expand into IDE or orchestrator workflows through headless `--mode rpc` and `pi-acp`. |
| **Ecosystem, Partnerships & Moats** | Normalizes four provider wire protocols (`OpenAI Completions`, `OpenAI Responses`, `Anthropic Messages`, `Google GenAI`) inside `pi-ai`. Moat rests on minimalist culture and `npm` extension velocity rather than built-in security. |
| **Retention, Expansion & Risks** | Open JSONL logs and `MIT` licensing keep switch friction low. Risks include unconfined host `bash` calls, unattested `npm` extensions, desynced code-versus-chat forks, and `pi`-versus-`omp` fragmentation. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target `Pi` teams that struggle with unattested `npm` security packs, unsandboxed host `bash` runs, or `/fork` JSONL branches that diverge from working files.
* **Migration & proof-of-value motion:** Deliver an opt-in `<1k`-token 4-tool profile inside `<40 MB` pure-Rust `srx-agent` (`FF-AGT-001`, `ADR-0001`, `ADR-0002`) with `cacheRetention: "none"` compaction (`ADR-0007`). Bind `/fork` to `HolisticCheckpoint` + `srx-vcs` `ChangeId` worktrees (`ADR-0003`), and keep `pi-acp` optional.
* **Counter-messaging:** Keep lean prompt discipline and branchable trajectories without `Node.js` or Bun. Gain immutable `srx-sandbox`, `Cedar` policies, and `sigstore`-verified `WASI 0.3` extensions in one Rust binary (`ADR-0004`–`ADR-0006`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Compact `<1k`-token prompt and 4-tool baseline preserves context space for local models and keeps behavior predictable.
* Branchable JSONL session trees (`/tree`, `/fork`) solve exploratory backtracking cleanly.
* Cache-safe compaction (`cacheRetention: "none"`) avoids evicting hot prompt caches during long sessions.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `<1k`-token minimal profile (`srx-agent`):** Ships an opt-in lean 4-tool baseline inside `<40 MB` idle RSS with zero Node.js/Bun runtime, escalating smoothly to hash-anchored edits, LSP/DAP, and `psychoscript` PTC (`ADR-0001`, `ADR-0002`, `FF-AGT-001`).
* **Atomic worktree + session tree branching:** Stores forked session DAGs in `srx-kernel.db` linked to `HolisticCheckpoint` manifests and `srx-vcs` `ChangeId` worktrees so branching a thread can atomically branch code and DB state (`ADR-0003`).
* **Cache-safe compaction by default:** Applies non-caching transient markers across summarization calls inside `AgentRuntime` with deterministic prompt prefix ordering (`ADR-0007`).
* **First-party kernel security:** Keeps `srx-sandbox` (`Landlock`, `seccomp`, optional microVM), `Cedar` policies, egress proxies, and `sigstore`-verified `WASI 0.3` extensions immutable in core, while keeping optional `pi-acp` interop available (`ADR-0004`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never delegate OS sandboxing, permissions, or MCP authorization to unaudited third-party npm packages.
* Never require Node.js or Bun to run a minimal coding-agent loop.
* Never decouple session forks from worktree state, checkpoints, and merge-queue provenance.

---

## Primary Sources

* [earendil-works/pi Repository](https://github.com/earendil-works/pi)
* [Pi Official Site](https://pi.dev)
* [npm: `@earendil-works/pi-coding-agent`](https://www.npmjs.com/package/@earendil-works/pi-coding-agent)
* [OMP Dossier](../omp/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1, 18.2, 19)
* [OMP Dossier](../omp/README.md)
* [Senpi Dossier](../senpi/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
