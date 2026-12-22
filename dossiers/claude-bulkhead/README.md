# claude-bulkhead

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [dooly6276/claude-bulkhead](https://github.com/dooly6276/claude-bulkhead)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Zero-dependency **Node.js** `PreToolUse` hook scripts (`npx claude-bulkhead setup`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`claude-bulkhead`** (`dooly6276/claude-bulkhead`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dooly6276/claude-bulkhead` | SPDX `MIT` | release `v0.5.4` | stars `32` | pushed `2026-12-14` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Installs hooks via `npx claude-bulkhead setup` for supported agent CLIs. |
| **TUI** | None | No interactive terminal UI ships upstream. |
| **Desktop GUI** | None | No desktop application exists. |
| **IDE** | None | No native editor integration outside local hook configuration files. |
| **Web** | None | No browser interface exists. |
| **Mobile** | None | No iOS or Android app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hook installer:** Runs `npx claude-bulkhead setup` to wire `PreToolUse` JSON filters across multiple CLI configs.
* **Cross-agent targets:** Supports `Claude Code`, `GitHub Copilot CLI`, `Cursor`, and `OpenCode` hook paths.
* **Actionable denial JSON:** Emits `permissionDecision: "deny"` paired with safe alternatives (specific PID, open port, or explicit file path).
* **Zero npm dependencies:** Ships pure Node.js scripts with no transitive runtime packages to audit.

---

## Core Concepts & Technical Mechanisms

`claude-bulkhead` (`dooly6276/claude-bulkhead`) is a zero-dependency `MIT` Node.js hook suite (`32` stars) that guards parallel coding agents against local resource collisions by intercepting `PreToolUse` Bash and PowerShell calls.

* **`PreToolUse` interception:** Inspects queued Bash or PowerShell JSON tool calls before the CLI executes them.
* **Kill guard (`pkill`):** Blocks broad `pkill` commands that could terminate processes belonging to sibling agent sessions.
* **Port guard:** Tracks active listening ports per session to avoid bind collisions across parallel dev servers.
* **Git stage guard:** Denies broad `git add -A`, `git add .`, and destructive worktree actions inside shared checkouts.
* **Memory and wait guards:** Limits heavy concurrent commands to reduce local RAM spikes and system stalls.
* **Actionable recovery hints:** Returns `permissionDecision: "deny"` with safe alternatives such as targeted PIDs, free ports, or explicit paths.
* **Zero transitive dependencies:** Avoids npm dependency bloat so operators audit every hook line directly.
* **Regex string-parse weakness:** Matching raw shell strings misses aliases, wrapper scripts, subshells, and indirect invocations.
* **TOCTOU race window:** Checking live PIDs and ports ahead of execution lacks atomic kernel reservation.
* **Node.js spawn overhead:** Launches a Node.js interpreter process on every single intercepted tool invocation.

```mermaid
flowchart LR
    Agent["Agent CLI (Claude / Copilot / Cursor / OpenCode)"] --> Hook["PreToolUse Node.js Hook"]
    Hook --> Guards["Kill / Port / Git Stage / Memory Guards"]
    Guards -->|deny + hint| Agent
    Guards -->|allow| Host["Shared Host OS (TOCTOU Race Window)"]
    Sharbh["Sharbh srxd (Atomic Broker + CoW Worktrees + srx-guard)"] -.supersedes.-> Hook
```

---

## Release Notes and Feature Evolution

* **`v0.5.4` (verified `2026-12-20`, `32` stars):** Active `MIT` release covering `pkill`, port, git staging, memory, and wait guards across `4` agent CLIs.
* **Update cadence:** Pushed `2026-12-14` with focused heuristic refinements.
* **Minimal footprint:** Maintains zero external npm dependencies across releases.

---

## Application Settings, Keybindings, and Configuration Schema

| Guard / Control | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `npx claude-bulkhead setup` | Install | Writes `PreToolUse` hook entries | Built into `srxd` with zero setup |
| Kill guard | Process | Denies broad `pkill` patterns | `srx-sandbox` PID namespace isolation |
| Port guard | Network | Flags busy ports with open hint | Atomic ephemeral port leases in `srxd` |
| Git stage guard | VCS | Blocks `git add -A` / `git add .` | Isolated CoW worktree per agent (`srx-vcs`) |
| Memory / wait guard | Resources | Throttles heavy parallel commands | OS cgroups / Resource Lease Broker |
| `permissionDecision: "deny"` | UX feedback | Returns concrete safe alternative | In-process `srx-guard` structured hints |

---

## Developer Workflow Analysis

1. **Hook installation:** Developer runs `npx claude-bulkhead setup` to attach `PreToolUse` scripts to `Claude Code`, `Copilot`, `Cursor`, or `OpenCode`.
2. **Pre-call screening:** Each Bash or PowerShell call spawns Node.js to parse command text against kill, port, git, and memory rules.
3. **Self-correction:** Denied calls return `permissionDecision: "deny"` with a specific PID, free port, or explicit file path so the agent retries safely.
4. **Sharbh upgrade:** `srxd` eliminates shared-tree collisions structurally with CoW worktrees, PID namespaces, atomic port leases, and sub-millisecond in-process `srx-guard` checks (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `32` GitHub stars on `dooly6276/claude-bulkhead`, release `v0.5.4`, pushed `2026-12-14`, SPDX `MIT`.
* **Runtime dependencies:** `0` external npm packages.
* **Per-call hook latency:** Exact Node.js spawn overhead per intercepted tool call remains `Unmeasured`.
* **Bypass rate:** Coverage against indirect scripts and subshells remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Practical collision focus:** Directly addresses real developer headaches (sibling `pkill`, port clashes, stray `git add -A` commits, RAM exhaustion).
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `dooly6276/claude-bulkhead` `v0.5.4` as of `2026-12-20`.
* **Advisory hook bypass (pain point):** Shell regex checks cannot stop scripts, aliases, or subshells from issuing forbidden operations.
* **Race conditions (pain point):** Pre-execution checks cannot hold atomic locks on ports, PIDs, or worktree indexes.
* **Per-call Node.js cold start (pain point):** Spawning Node.js on every tool call adds latency during high-frequency agent loops.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Zero-dependency `MIT` design; targets genuine multi-agent local collisions; actionable `permissionDecision: "deny"` hints encourage self-correction; supports `4` popular CLIs. |
| **Weaknesses** | Advisory regex string parsing misses indirect scripts/subshells; TOCTOU races on ports/PIDs; Node.js cold-start per tool call; no kernel isolation or ADE integration. |
| **Opportunities** | Preserving actionable recovery hints inside sub-millisecond Rust `srx-guard` backed by atomic `srxd` resource leases and kernel namespaces. |
| **Threats** | Native daemon worktree and sandbox managers solving collisions structurally and retiring external hook shims. |

### Strategic Takeaways

* **SO:** Keep actionable denial hints ("use port X", "target PID Y", "stage explicit paths") inside in-process `srx-guard`.
* **WO:** Eliminate shared-checkout git collisions structurally by giving every agent its own CoW worktree (`srx-vcs`).
* **ST:** Enforce PID isolation and memory limits via kernel namespaces and cgroups (`srx-sandbox`, `ADR-0007`), never shell regex alone.
* **WT:** Never rely on external per-call Node.js hooks for security or atomic resource coordination.

---

## Competitive Positioning and TCO

| Dimension | `claude-bulkhead` (`v0.5.4`) | `Sharbh` (`srxd` + `srx-guard`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT` (`$0`, zero npm deps) | `MIT` core (`$0`) | Zero external hooks |
| **Enforcement Boundary** | Advisory Node.js regex hook | Atomic `srxd` Broker + OS namespaces | Kernel-enforced |
| **Cold-Start Overhead** | Node.js spawn per call | In-process Rust (sub-ms) | Zero spawn overhead |
| **Shared-Tree Safety** | Denies `git add -A` text | Isolated CoW worktree per agent | Collision-free design |
| **Recovery Hints** | `permissionDecision: "deny"` | Structured RPC denial hints | Fast agent self-repair |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Parallel CLI User** | Stop sibling agents from killing servers or committing junk. | Regex hooks still miss indirect scripts and races. | Low; standalone hook config. | Atomic `srxd` leases + CoW worktrees. |
| **Security Auditor** | Verify guards cannot be bypassed by subshells. | Text parsing cannot guarantee containment. | Zero; native OS primitives. | `srx-sandbox` + `Cedar` rules (`ADR-0007`). |
| **Agent Loop Tuner** | Keep pre-tool guard latency negligible. | Node.js spawns on every shell invocation. | Low; no data store migration. | In-process Rust `srx-guard`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Agent invokes wrapper script masking `pkill`. | Raw command string regex. | Isolate sibling PIDs via kernel namespaces. |
| **Tampering** | Concurrent session races `git add` in shared repo. | Blocks `git add -A` / `git add .`. | Separate CoW worktree per agent session. |
| **Repudiation** | Denied or bypassed call leaves no durable trace. | Inline JSON denial reply. | Log guard verdicts in `srx-audit.db`. |
| **Information Disclosure** | Sibling agent inspects process list / ports. | Port collision warning. | Namespace PID and loopback views in `srx-sandbox`. |
| **Denial of Service** | Parallel builds exhaust host RAM despite hook. | Advisory memory/wait guard. | Enforce hard cgroup/job-object memory caps. |
| **Elevation of Privilege** | Agent disables hook config file inside repo. | User-level hook placement. | Immutable daemon-side `srx-guard` inside `srxd`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent runs `pkill` inside shell script** | High | High | Sibling agents killed abruptly | Hook misses nested call | PID namespace isolation blocks cross-kill. |
| **Port race between check and bind** | Medium | Medium | Dev server fails on `EADDRINUSE` | Startup error | Atomic port lease reserved inside `srxd`. |
| **New PowerShell alias bypasses regex** | Medium | High | Destructive git/process op | Missing rule match | Structural CoW worktree + OS sandbox rules. |
| **High-frequency calls slow on Node spawn** | Low | Medium | Sluggish agent turn loop | Latency spike | Zero-spawn in-process Rust `srx-guard`. |
| **Host OOM on unguarded heavy build** | High | Medium | Workstation freezes | Memory pressure | Hard Broker RAM leases kill only offending job. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo developers and small teams running parallel `Claude Code`, `GitHub Copilot CLI`, `Cursor`, or `OpenCode` sessions inside one shared local checkout. |
| **Positioning & Messaging** | `claude-bulkhead` positions as a zero-dependency `MIT` `PreToolUse` guard suite stopping sibling `pkill` kills, port clashes, stray `git add -A` commits, and RAM spikes with recovery hints. |
| **Distribution & Acquisition Channels** | One-line npm execution (`npx claude-bulkhead setup`) and open-source discovery on `dooly6276/claude-bulkhead` (`v0.5.4`, `32` stars). |
| **Pricing, Packaging & Monetization** | Free open-source `MIT` package (`$0`, zero external npm dependencies) with no paid tier or commercial offering disclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Operators install hooks in seconds, receive `permissionDecision: "deny"` JSON hints (exact PID, open port, explicit paths), and let agents self-correct mid-loop. |
| **Ecosystem, Partnerships & Moats** | Multi-CLI hook compatibility (`Claude Code`, `Copilot CLI`, `Cursor`, `OpenCode`) and auditable zero-dependency JS files drive quick grassroots adoption. |
| **Retention, Expansion & Risks** | Shell regex bypasses via subshells or aliases, `TOCTOU` port/PID races, and Node.js cold-start spawns per tool call fail under heavy parallel automation. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Convert parallel CLI users the moment an agent bypasses shell regex via a wrapper script, hits a `TOCTOU` port/PID race, or slows down under per-call Node.js cold starts.
* **Migration and proof-of-value motion:** Move hook-guarded workflows into `<50 MB` `srxd` with isolated CoW worktrees per agent (`srx-vcs`), atomic ephemeral port/RAM leases, PID namespaces (`srx-sandbox`, `ADR-0007`), and sub-millisecond in-process `srx-guard` (`ADR-0001`).
* **Counter-messaging:** Keep `claude-bulkhead`'s best UX idea—actionable denial recovery hints logged in `srx-audit.db`—while replacing fragile string-regex hooks with structural kernel and worktree isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes claude-bulkhead Effective Today

* Targets real multi-agent collisions: broad kills, port clashes, stray git commits, and RAM spikes.
* Returns concrete recovery hints inside `permissionDecision: "deny"` so agents self-correct automatically.
* Ships zero external npm dependencies for fast manual inspection.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Atomic daemon broker (`srxd`):** Owns session PID groups, ephemeral port leases, worktree locks, and memory limits atomically.
* **Kernel isolation (`srx-sandbox`, `ADR-0007`):** Prevents one agent from signaling or killing sibling processes regardless of shell wrappers.
* **CoW worktrees and in-process `srx-guard`:** Eliminates shared-tree `git add -A` collisions by design and emits sub-millisecond structured recovery hints with zero Node.js spawns (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* String-based shell command parsing as a primary safety boundary.
* TOCTOU races from external pre-execution port and PID checks.
* Shared working trees that expose sibling edits to stray commits.

---

## Primary Sources

* [dooly6276/claude-bulkhead GitHub repository](https://github.com/dooly6276/claude-bulkhead)
* [claude-bulkhead Releases (`v0.5.4`)](https://github.com/dooly6276/claude-bulkhead/releases)
* [Claude Code Hooks Reference](https://docs.anthropic.com/en/docs/claude-code/hooks)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
