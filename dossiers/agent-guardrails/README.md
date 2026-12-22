# Agent Pre-Execution Guardrails

* **Category:** Section 6. Security, Vulnerability and Code-Review Agentic Harnesses
* **Cluster Scope:** 4 pre-execution policy hooks, TDD guards, and fail-closed agent firewalls
* **Access & License:** Permissive (`MIT`) and unstated licenses; see table
* **Language / Stack:** TypeScript hook runners, Python policy firewalls, and agent CLI interceptors
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [kenryu42/cc-safety-net](https://github.com/kenryu42/cc-safety-net) | [nizos/tdd-guard](https://github.com/nizos/tdd-guard) | [prismorsec/prismor](https://github.com/prismorsec/prismor) | [sanflow10/superagent](https://github.com/sanflow10/superagent)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kenryu42/cc-safety-net` | SPDX `MIT` | release `v2.10.2` | stars `2,267` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Strong | All four entries intercept shell or tool calls issued by CLI coding agents. |
| **TUI** | None | Tools run as headless hooks or middleware rather than interactive TUIs. |
| **Desktop GUI** | None | No entry provides a native desktop approval console. |
| **IDE** | Partial | Hook integrations target Cursor and similar editors through CLI rules. |
| **Web** | None | No entry ships a browser policy dashboard. |
| **Mobile** | None | No entry delivers mobile push approvals for blocked actions. |
| **Tablet** | None | No entry provides a tablet approval layout. |
| **TV** | None | No entry provides a wallboard security display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Pre-tool-use hook interception:** `cc-safety-net` registers CLI PreToolUse JSON hooks to block destructive Git/filesystem commands (`rm -rf`, `git push --force`, `git reset --hard`) before execution.
* **TDD enforcement guards:** `tdd-guard` intercepts file writes unless a corresponding failing test exists first, enforcing red-green-refactor sequencing.
* **Rule-based prompt/action firewalls:** `prismor` and `superagent` screen tool arguments and outbound HTTP payloads for secret leaks, SQL drops, and prompt-injection patterns.
* **Per-CLI configuration lock-in:** Each wrapper requires manual hook registration inside vendor-specific settings files (`.claude/settings.json`, `.codex/hooks.json`).

---

## Core Concepts and Technical Mechanisms

This cluster groups four runtime guardrails that block unsafe tool calls before execution. Their interception models guide Sharbh's native `srx-sandbox` and `Cedar` policy engine.

* **Pre-tool JSON hook:** `cc-safety-net` inspects shell calls inside `PreToolUse` callbacks and blocks destructive `Git` or filesystem commands.
* **Secret-read interception:** `cc-safety-net` and `Prismor` screen tool inputs and block access to local credential paths or token leaks.
* **TDD sequence gate:** `tdd-guard` checks repository test state before file edits and stops changes without a prior failing test.
* **Fail-closed verdict model:** `superagent` returns `allow`, `deny`, or `escalate` outcomes for each intercepted tool invocation.
* **Audit log emission:** `superagent` records policy verdicts and host command metadata to support post-run review.
* **Regex bypass gap:** String-matched command filters miss indirect wrappers such as `sh -c`, `python -c`, and nested subshells.
* **Host confinement gap:** Hook callbacks evaluate arguments before execution, yet approved commands still run outside an OS sandbox like `Landlock` or `Seatbelt`.

```mermaid
flowchart LR
    Agent["Coding Agent Tool Call"] --> Hook["Pre-Execution Hook (TS / Python)"]
    Hook --> Destruct["Command Safety Net (rm / force-push)"]
    Hook --> Tdd["TDD Guard (Failing Test First)"]
    Hook --> Fw["Policy Firewall (Secrets / Injection)"]
    Destruct --> Allow{"Allow or Block"}
    Tdd --> Allow
    Fw --> Allow
    Allow -- "Pass" --> Exec["Host Shell (Unsandboxed!)"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **cc-safety-net** | `kenryu42/cc-safety-net` | `MIT` | TypeScript | Intercepts tool calls to block destructive Git commands and secret reads. | `topic-coding-agent.json` |
| **tdd-guard** | `nizos/tdd-guard` | `MIT` | TypeScript | Watches file edits through hooks and blocks changes that break TDD order. | `awesome-claude-code.md`, `topic-agentic-coding.json` |
| **Prismor** | `prismorsec/prismor` | Unstated | Policy Hook | Evaluates each tool call against policy and hides secrets from model context. | `awesome-agent-orchestrators.md` |
| **superagent** | `sanflow10/superagent` | `MIT` | Python | Applies fail-closed allow, deny, or escalate verdicts with an OS sandbox log. | `topic-agent-orchestrator.json` |

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **CLI PreToolUse hook wave (`cc-safety-net`)** | Registered JSON hooks blocking destructive Git commands and secret reads. | Proved pre-execution denial catches common agent mistakes early. |
| **Process invariant guard (`tdd-guard`)** | Blocked file writes unless a failing test existed first. | Automated red-green-refactor order via CLI callbacks. |
| **Policy firewall wave (`Prismor`, `superagent`)** | Added allow/deny/escalate verdicts and secret hiding in TS/Python middleware. | Mapped cleanly onto human-in-the-loop approval queues. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Hook File | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `.claude/settings.json` / `.codex/hooks.json` | Repo / user | Registers PreToolUse hook scripts per vendor CLI. |
| Destructive command rules (`cc-safety-net`) | Hook config | Regex rules blocking `rm -rf`, `git push --force`, `git reset --hard`. |
| TDD hook toggle (`tdd-guard`) | Hook config | Enforces failing-test-first sequencing on file writes. |
| Verdict modes (`superagent`) | Policy config | Returns `APPROVE`, `REJECT`, or `ESCALATE` decisions. |

---

## Developer Workflow Analysis

1. **Install hook scripts:** Operator registers TypeScript or Python PreToolUse hooks in vendor-specific JSON files.
2. **Intercept tool call:** Coding agent emits a shell or file-write call routed through the callback script.
3. **Evaluate rule checks:** Guard checks regex blocklists, TDD state, or secret patterns before execution.
4. **Allow, block, or escalate:** Hook returns pass/fail JSON or prompts the developer to approve.
5. **Accept host gap:** Approved commands still run on the unsandboxed host shell without OS confinement.

---

## Empirical Metrics and Benchmarks

* **Hook invocation latency:** Spawning Node.js/Python interpreters on every tool call adds tens to hundreds of milliseconds compared to in-process Rust `Cedar` evaluation (`Unmeasured` head-to-head).
* **Bypass surface:** String/regex command blocking misses obfuscated shell wrappers, subshells, scripts, and interpreter one-liners (`python -c`, `sh -c`).
* **False-positive disruption:** Rigid TDD hooks block legitimate refactoring or config edits unless manually toggled off.

---

## Security Posture, CVEs, and User Pain Points

* **Fail-open wrapper fragility:** If a hook crashes, times out, or encounters an unexpected JSON schema, poorly configured hosts fail open directly to full user shell privileges.
* **Trivial shell-evasion bypasses:** Regex guards on raw shell strings fail against base64 decoding, variable expansion, aliases, and symlink indirection.
* **No kernel isolation:** Blocking commands in user-space hooks does not enforce `Landlock`, `seccomp`, Seatbelt, or egress allowlists at the OS boundary.
* **Untrusted repo override risk:** Repository-checked hook configs can silently disable guardrails if not pinned to the user-global trust root.

---

## Architectural Trade-offs and Limitations

* **Bypassable client-side hooks:** Agent CLI hook scripts run as user-space callbacks. Misconfigured shells or alternate binaries bypass them.
* **No kernel enforcement:** Regex command blockers cannot stop indirect writes inside scripts, subshells, or compiled build tools.
* **Scripting runtime overhead:** Node or Python startup on every tool call adds latency and expands the trusted code base.
* **Untrusted repo config risk:** Local project hook configs can silently weaken guard rules if merged without fail-closed precedence.
* **No unified secret proxy:** Only `Prismor` attempts to keep raw secrets outside model context; none ship a full proxy vault.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Stops destructive Git commands and secret reads early (`cc-safety-net`); enforces TDD order (`tdd-guard`); models 3-way verdicts (`superagent`). |
| **Weaknesses** | User-space JS/Python hooks bypassable by subshells/scripts; fail-open crash risk; tens-to-hundreds ms startup per call; untrusted repo override risk; no OS sandbox. |
| **Opportunities** | Replacing regex callbacks with microsecond in-process `Cedar` + OS confinement closes every bypass gap permanently. |
| **Threats** | Kernel-backed `srx-sandbox` (`Landlock`/`seccomp`/Seatbelt) renders user-space regex hooks obsolete. |

### Strategic Takeaways

* Promote `APPROVE`/`REJECT`/`ESCALATE` verdicts and TDD checks natively into `srx-sandbox` + `srx-verify` behind microsecond `Cedar` evaluation.
* Lock user/org policies strictly above repo files so untrusted repos cannot disable guardrails.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Guardrail cluster (`4` repos)** | `MIT` + unstated (TS/Python) | Node/Python startup per tool call (`Unmeasured` ms); offline local | Zero license fee; high bypass/maintenance cost |
| **Vendor CLI built-in hooks** | Proprietary/per-CLI | Tied to `.claude/settings.json` / `.codex/hooks.json` | Fragmented per-vendor policy drift |
| **Sharbh (`srx-sandbox` + `Cedar`)** | Pure-Rust **`MIT`** kernel gate | Microsecond in-process `Cedar` + OS confinement; full `Airgap-Local` | Zero license cost; one fail-closed policy plane |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Solo agent operator** | Prevent accidental `rm -rf` or force-push disasters during fast loops. | Low switching cost: adopt default `Cedar` rules in `srx-sandbox`. |
| **TDD-focused engineer** | Keep agents writing failing tests before changing implementation files. | Easy migration from `tdd-guard` hooks to `srx-verify` TDD gates. |
| **Security architect** | Guarantee untrusted scripts cannot bypass regex filters or fail open. | Strong push off user-space hooks to `Landlock`/`seccomp`/Seatbelt. |

---

## STRIDE Threat Model

| Threat | Mechanism in Guardrails Cluster | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Obfuscated aliases, subshells, or `sh -c` evade regex command guards. | Enforce syscall-level `Landlock`/`seccomp`/Seatbelt in `srx-sandbox`. |
| **Tampering** | Repo-checked hook configs disable guardrails silently. | Pin user/org `Cedar` policies above untrusted repo configs. |
| **Repudiation** | Ad-hoc hook stdout lacks cryptographically signed verdicts. | Record signed policy decisions and waivers in `srx-audit.db`. |
| **Information Disclosure** | Raw secrets live in model context except partially in `Prismor`. | Strip secrets from child envs; inject inside host egress proxy. |
| **Denial of Service** | Spawning Node/Python per call adds latency or crashes fail-open. | Evaluate typed `Cedar` rules in-process in microseconds, fail-closed. |
| **Elevation of Privilege** | Approved calls run on an unsandboxed host shell with full rights. | Confine every approved call inside `srx-sandbox` boundaries. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Hook crashes and fails open to shell** | Critical | Medium | Exit-code monitor | Enforce fail-closed in-process `Cedar` evaluation in `srxd`. |
| **`python -c` bypasses regex command block** | Critical | High | Syscall block | Enforce OS-level `Landlock`/`seccomp`/Seatbelt isolation. |
| **Untrusted repo overrides safety hooks** | High | Medium | Precedence audit | Lock user/org policy precedence strictly above repo files. |
| **Rigid TDD hook blocks config refactor** | Low | High | Friction / override | Support scoped `Cedar` exceptions with `ChangeId` receipts. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CLI coding-agent operators, TDD practitioners, and AppSec engineers who guard `.claude/settings.json`, `.codex/hooks.json`, and Cursor shells. |
| **Positioning & Messaging** | Lightweight `4`-repo pre-execution safety cluster (`cc-safety-net`, `tdd-guard`, `Prismor`, `superagent`) that stops `rm -rf`, force pushes, and secret reads via hooks. |
| **Distribution & Acquisition Channels** | GitHub (`kenryu42/cc-safety-net` at `2,267` stars/`v2.10.2`, `nizos/tdd-guard`, `prismorsec/prismor`, `sanflow10/superagent`) plus awesome-list and npm/PyPI installs. |
| **Pricing, Packaging & Monetization** | `$0` OSS (`MIT` for `cc-safety-net`, `tdd-guard`, `superagent`; unstated license on `Prismor`; `Undisclosed` commercial tiers across the `4` repos). |
| **Sales Motion & Adoption Loop** | Copy JSON `PreToolUse` hook snippets into vendor CLI settings, block one accidental destructive Git command or skipped test, and share rules across teammates. |
| **Ecosystem, Partnerships & Moats** | Vendor CLI hook conventions drive rapid bottom-up adoption, yet create zero moat because policies fragment across TypeScript/Python regex scripts. |
| **Retention, Expansion & Risks** | Immediate command-block feedback retains solo users; `python -c`/`sh -c` regex bypasses, fail-open hook crashes, Node/Python latency, and untrusted repo overrides block enterprise trust. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target security leads and CLI developers whose `PreToolUse` regex hooks fail open on crash, slow down every tool call, or fall to `python -c` and subshell wrappers.
* **Migration & proof-of-value motion:** Replace fragmented `.claude/settings.json` and `.codex/hooks.json` scripts with `MIT` `srx-sandbox` and `srx-verify` (`FF-SEC-001`, `ADR-0007`). Gain microsecond `Cedar` `APPROVE`/`REJECT`/`ESCALATE` verdicts, `Landlock`/`seccomp`/Seatbelt isolation, TDD gates, and host secret-proxy injection.
* **Crisp counter-messaging:** Position Sharbh as a kernel-enforced, fail-closed policy plane immune to shell obfuscation and untrusted repo config overrides.

---

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Pre-execution denial (`cc-safety-net`, `superagent`) stops destructive Git resets, force pushes, and credential leaks before damage occurs.
* Process invariants (`tdd-guard`) enforce test-first discipline automatically instead of prompt reminders alone.
* Three-way verdicts (`APPROVE`, `REJECT`, `ESCALATE`) map cleanly onto human-in-the-loop review queues.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Kernel-level `srx-sandbox`:** Enforces file, process, and network policy via OS primitives (`Seatbelt`, `Landlock`, `seccomp`), not regex hooks (`ADR-0004`, `ADR-0007`, `FF-SEC-001`).
* **Zero-trust `Cedar` engine:** Evaluates typed allow, deny, and escalate rules in microseconds with zero Node or Python startup cost (`ADR-0002`, `ADR-0005`).
* **Fail-closed config precedence:** Locks user and org policy above repository files so untrusted repos cannot disable safety gates (`ADR-0001`).
* **Secret proxy isolation:** Keeps API tokens outside model context and injects short-lived credentials only at approved egress hops (`ADR-0006`).
* **Integrated TDD and oracle gates:** Enforces test-first checks and anti-tamper rules inside `srx-verify` across every worker surface (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Regex-only command filters that indirect scripts or child processes defeat.
* Client-side hook scripts that add latency on every tool call and fail open on crash.
* Advisory prompt rules that mix policy enforcement with untrusted repository files.
* Headless-only logs with no interactive approval inbox on desktop, web, or mobile.

---

## Primary Sources

* [kenryu42/cc-safety-net (`MIT`)](https://github.com/kenryu42/cc-safety-net)
* [nizos/tdd-guard (`MIT`)](https://github.com/nizos/tdd-guard)
* [prismorsec/prismor](https://github.com/prismorsec/prismor)
* [sanflow10/superagent](https://github.com/sanflow10/superagent)

---

## Cross-References

* [Cedar Policy Dossier](../cedar-policy/README.md)
* [OPA Dossier](../opa/README.md)
* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Sandbox Specification](../../specs/sandbox.md)
* [Sandbox ADR](../../adr/0007-sandbox.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
