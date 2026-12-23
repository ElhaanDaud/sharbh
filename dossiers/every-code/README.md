# Every Code

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [just-every/code](https://github.com/just-every/code) | [justevery.com](https://justevery.com)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (community fork of `openai/codex`; Cargo and Bazel builds, npm wrapper `@just-every/code` exposing `code` and `coder` binaries)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Every Code** (`just-every/code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `just-every/code` | SPDX `Apache-2.0` | release `v0.6.196` | stars `4,061` | pushed `2026-10-29` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Installs `code` and collision-free `coder` alias via `@just-every/code`. |
| **TUI** | Full | Interactive terminal UI with `/themes` presets, bounded caches, and inline CDP screenshots. |
| **Desktop GUI** | None | Terminal-first fork of `codex`; no standalone desktop IDE. |
| **IDE** | None | Avoids colliding with VS Code `code` command via `coder` alias. |
| **Web** | Partial | Integrates headless browser automation over Chrome DevTools Protocol (`CDP`). |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Binary alias:** Installs both `code` and `coder` so users can avoid VS Code CLI path collisions.
* **Companion CLI orchestration:** Optional Node.js helper setup invokes Claude, Gemini, and Antigravity CLIs alongside `code`.
* **Build dual-stack:** Root contains both Cargo and Bazel (`BUILD.bazel`, `.bazelrc`, `.bazelversion`) files plus `.codex/` configs.

---

## Core Concepts and Technical Mechanisms

* **Upstream `openai/codex` fork:** Extends the Rust `openai/codex` workspace with dual Cargo and Bazel (`BUILD.bazel`, `.bazelrc`, `.bazelversion`) builds plus `.codex/` configs.
* **Collision-free CLI packaging:** Distributes `@just-every/code` on npm with both `code` and `coder` entry points to avoid VS Code `$PATH` collisions.
* **`Auto Drive` multi-agent loop:** Coordinates long-horizon tasks across `/plan`, `/code`, and `/solve` slash commands for `gpt-5.5` plan passes and `gpt-5.4-mini` execution loops.
* **Decoupled `Auto Review` watcher:** Runs background diff checks on ghost commits in a separate worktree so `Esc` and typing stay responsive.
* **Lightweight review model tier:** Dispatches parallel `Auto Review` passes on models like `codex-5.1-mini-high` to flag regressions and prepare fixes.
* **Bounded runtime state maps:** Enforces hard caps with deterministic trim and compaction rules inside `core`, coordinator, and TUI caches to stop OOM leaks.
* **Queryable review metadata:** Retains branch and worktree linkage on archived agent reviews so `Auto Drive` inspects prior outcomes without duplicate work.
* **Non-blocking history notes:** Appends completed `Auto Review` findings as visible transcript notes instead of foreground task interruptions.
* **Headless `CDP` browser checks:** Automates browser sessions through Chrome DevTools Protocol (`CDP`) and renders captured screenshots inline inside the TUI.
* **Unified settings and themes:** Configures `OPENAI_API_KEY` or ChatGPT auth, safety modes, model effort (`medium`, `high`, `xhigh`), `MCP` servers, and `/themes` via `/settings`.
* **Companion CLI wrapper setup:** Invokes external Claude, Gemini, and Antigravity CLIs through optional Node.js helpers alongside `AGENTS.md` project instructions.

```mermaid
flowchart LR
    Tui["TUI (code / coder)"] --> Drive["Auto Drive Coordinator (Bounded Maps)"]
    Drive --> Agents["/plan /code /solve (Multi-CLI Agents)"]
    Drive --> Review["Decoupled Auto Review (Non-Blocking)"]
    Review --> Meta["Branch + Worktree Review Metadata"]
    Agents --> Cdp["CDP Headless Browser + Inline Screenshots"]
    Agents --> Mcp["MCP Servers + Safety Modes"]
```

---

## Release Notes and Feature Evolution

* **`v0.6.196` (`2026-09-29`, pushed `2026-10-29`, `4,061` stars, `248` forks, `Apache-2.0`):** Focused on long-session stability. Decoupled Auto Review from foreground input (`Esc` stays instant), added hard-capped coordinator and TUI state maps, compacted archived terminal agents, added deterministic TUI housekeeping stops, and updated Auto Drive defaults (`gpt-5.5` planning, `gpt-5.4-mini` fast loops).

---

## Application Settings, Keybindings, and Configuration Schema

* **Authentication options:** Accepts ChatGPT subscription login (Plus, Pro, Team) or usage-based `OPENAI_API_KEY`.
* **Safety modes:** Offers read-only, approval-gated, and workspace-sandboxed execution inherited from `openai/codex`.
* **Live theme switching:** Exposes accessible preset themes and custom accents through `/themes`.
* **MCP configuration:** Extends filesystem, database, and API access via `MCP` entries.
* **Reasoning control:** Tunes model reasoning depth (`medium`, `high`, `xhigh`) per planning or coding loop.

---

## Developer Workflow Analysis

1. **Install CLI:** Developer runs `npm install -g @just-every/code` and invokes `coder` if VS Code owns `code`.
2. **Authenticate:** Developer signs in with a ChatGPT plan or exports `OPENAI_API_KEY`.
3. **Run Auto Drive:** Developer launches `/plan`, `/code`, or `/solve` for long-horizon work across companion CLIs.
4. **Monitor background review:** Auto Review checks diffs in parallel while the developer keeps typing or presses `Esc`.
5. **Inspect visual output:** Agent captures inline `CDP` browser screenshots to verify UI changes.

---

## Empirical Metrics and Benchmarks

* **Long-session stability:** Bounded caches and non-blocking Auto Review stress-tested under concurrent agent churn (vendor qualitative report; no numeric RSS published).
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness.
* **GitHub traction:** `4,061` stars and `248` forks on `just-every/code` (`Apache-2.0`), release `v0.6.196`.

---

## Security Posture, CVEs, and User Pain Points

* **External CLI blast radius:** Wrapping Claude, Gemini, and Antigravity CLIs inherits each external binary's credential, sandbox, and ToS posture.
* **CDP attack surface:** Attaching headless browser automation requires isolating browser profiles and untrusted page content.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Downstream fork drift against `openai/codex`, npm wrapper requirement, and `code` binary collision with VS Code.

---

## Architectural Trade-offs and Limitations

* **Upstream fork coupling:** Carrying `Auto Drive`, `Auto Review`, and `CDP` patches on top of `openai/codex` complicates rebase maintenance.
* **Terminal-only ergonomics:** Lacks a native GPU editor, mobile companion, and deterministic `Refinery` merge queue.
* **External subscription coupling:** Optional multi-CLI orchestration depends on third-party Node.js runtimes and vendor logins.

---

## SWOT Analysis

* **Strengths:** Battle-tested `Apache-2.0` Rust fork of `codex`, decoupled non-blocking Auto Review, hard-capped state maps, inline `CDP` screenshots, `/themes`, and `4,061` stars.
* **Weaknesses:** Fork maintenance tax vs upstream `codex`, npm install wrapper, `code` binary name collision, and no native GUI or merge queue.
* **Opportunities:** Directly validates bounded-map memory discipline, non-blocking background review notes, and instant `Esc` responsiveness in `srxd` and `srx-tui`.
* **Threats:** Upstream `openai/codex` changes can break fork invariants or absorb core multi-agent features.

---

## Competitive Positioning and TCO

| Dimension | Every Code (`v0.6.196`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Review concurrency | Decoupled Auto Review notes | Non-blocking `Refinery` + blind oracle |
| Long-session memory | Hard-capped state maps | Bounded ring buffers + SQLite archival |
| Browser checks | Built-in `CDP` screenshots | Optional `srx-sandbox` browser MCP |
| Multi-CLI posture | Orchestrates rival CLIs | First-party `srx-agent` + optional `ACP` |
| Binary naming | `code` / `coder` (collision risk) | Dedicated `srx` / `srxd` prefix |

* **Operational TCO:** Eliminating fork-rebasing overhead and Node.js companion wrappers reduces upgrade and debugging cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Power Codex user:** Wants non-blocking background reviews, themes, and inline browser screenshots without leaving the terminal.
* **Frontend agent builder:** Wants automated visual checks via `CDP` screenshots inside one agent session.
* **Platform engineering lead:** Wants bounded memory behavior over multi-hour autonomous runs without silent OOM growth.
* **Switching costs:** Low; `AGENTS.md`, `MCP`, and worktree-aware review workflows transfer directly to Sharbh.

---

## STRIDE Threat Model

| Category | Risk in Every Code (`v0.6.196`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Ambiguous `code` binary on `$PATH` | Unique `srx` binary namespace |
| **Tampering** | Prompt injection from browsed `CDP` pages | Isolated untrusted context tags + `Cedar` policy |
| **Repudiation** | Unlinked archived agent transcripts | Immutable `srx-audit.db` wave lineage |
| **Information Disclosure** | Plaintext `OPENAI_API_KEY` or browser cookies | OS keyring + ephemeral browser profiles |
| **Denial of Service** | Unbounded multi-agent churn | Hard-capped maps + token/CPU budgets |
| **Elevation of Privilege** | Delegated external CLI bypasses read-only mode | Uniform `srx-sandbox` wrapper on every worker |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Foreground input blocks during review | Operator cannot cancel runaway loop | High | Input latency probe | Decouple review queue; keep `Esc` local |
| Coordinator map grows unbounded | Multi-hour session OOM crash | High | Memory watermark alert | Enforce hard caps with archival compaction |
| `code` invokes VS Code instead of agent | Wrong binary executed | Low | Install doctor check | Use unambiguous `srx` binary name |
| Upstream `codex` fork conflict | Delayed security patches | Medium | Release drift tracker | Build clean-room first-party `srx-agent` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first power Codex users, frontend builders who want inline `CDP` browser screenshots, and platform leads who require bounded-memory multi-hour agent loops. |
| **Positioning & Messaging** | Positions Every Code (`just-every/code`, `justevery.com`) as a community `Apache-2.0` Rust fork of `openai/codex` that fixes long-session OOM leaks and foreground UI freezes. |
| **Distribution & Acquisition Channels** | Distributes via npm (`npm install -g @just-every/code` exposing `code` and `coder`) and GitHub releases (`v0.6.196`, `4,061` stars, `248` forks). |
| **Pricing, Packaging & Monetization** | Ships free `Apache-2.0` software (`$0`); users authenticate with ChatGPT plans (Plus, Pro, Team) or `OPENAI_API_KEY`; commercial revenue remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Open-source self-serve adoption: install `@just-every/code`, pick `/themes`, invoke `/plan`, `/code`, or `/solve` for Auto Drive, and monitor decoupled Auto Review notes. |
| **Ecosystem, Partnerships & Moats** | Builds on `openai/codex` Cargo/Bazel internals, `MCP` servers, and Node.js companion wrappers for Claude, Gemini, and Antigravity CLIs. |
| **Retention, Expansion & Risks** | Upstream `openai/codex` rebase drift, npm packaging friction, `code` binary collisions with VS Code, and missing GUI or `Refinery` merge queues create attrition risk. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target Codex power users frustrated by downstream `openai/codex` fork drift, Node.js companion wrappers, and `code` CLI collisions on `$PATH`.
* **Migration & proof-of-value:** Port `AGENTS.md`, `MCP`, and worktree reviews into `srxd` (`ADR-0001`), `srx-tui` (`ADR-0005`), and `srx-agent`. Upgrade advisory Auto Review into `Refinery` build checks and SSH-signed promotion (`ADR-0007`).
* **Counter-messaging:** Deliver bounded ring buffers, instant `Esc` cancellation, and optional `ACP` interoperability inside a clean-room `MIT` six-surface binary with zero fork tax.

---

## How Sharbh Surpasses or Uses This

### What Makes Every Code Effective Today

* Solves two real long-session pain points cleanly: hard-capped state maps for bounded memory and non-blocking Auto Review that never freezes `Esc` or typing.
* Preserves branch and worktree linkage on archived review metadata so operators can audit outcomes later.

### How Sharbh Outperforms or Uses It

* **First-party architecture without fork tax:** Adopts bounded caches, instant `Esc` preemption, and non-blocking history-visible review notes natively inside `srxd` and `srx-tui` (`ADR-0001`, `ADR-0005`).
* **Unified `MIT` core and binary hygiene:** Ships unambiguous `srx` binaries across all six surfaces with zero npm wrapper dependency.
* **Deterministic `Refinery` merge gate:** Upgrades advisory Auto Review notes into reproducible build/test checks plus human SSH-signed promotion (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Downstream fork maintenance burden against a fast-moving vendor CLI.
* Colliding `code` executable names on developer paths.
* Relying on external Node.js companion CLIs as the multi-agent backbone.

---

## Primary Sources

* [just-every/code Repository (Apache-2.0)](https://github.com/just-every/code)
* [Every Code Website](https://justevery.com)
* [just-every/code Releases](https://github.com/just-every/code/releases)

---

## Cross-References

* [Codex CLI Dossier](../codex-cli/README.md)
* [Claw Code Dossier](../claw-code/README.md)
* [VT Code Dossier](../vtcode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
