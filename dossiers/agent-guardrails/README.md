# Agent Pre-Execution Guardrails

* **Category:** Section 6. Security, Vulnerability and Code-Review Agentic Harnesses
* **Cluster Scope:** 4 pre-execution policy hooks, TDD guards, and fail-closed agent firewalls
* **Access & License:** Permissive (`MIT`) and unstated licenses; see table
* **Language / Stack:** TypeScript hook runners, Python policy firewalls, and agent CLI interceptors
* **Sharbh Verdict:** **Supersede**
* **Source / Distribution:** [kenryu42/cc-safety-net](https://github.com/kenryu42/cc-safety-net) | [nizos/tdd-guard](https://github.com/nizos/tdd-guard) | [prismorsec/prismor](https://github.com/prismorsec/prismor) | [sanflow10/superagent](https://github.com/sanflow10/superagent)
<!-- srx:research:start -->
* **Verified Snapshot:** umbrella `4` repositories (`MIT` + unstated licenses) | verified `2026-12-20` (`manual`)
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

## How Sharbh Surpasses or Uses This

### What Makes This Cluster Effective Today

* Pre-execution denial (`cc-safety-net`, `superagent`) stops destructive Git resets, force pushes, and credential leaks before damage occurs.
* Process invariants (`tdd-guard`) enforce test-first discipline automatically instead of prompt reminders alone.
* Three-way verdicts (`APPROVE`, `REJECT`, `ESCALATE`) map cleanly onto human-in-the-loop review queues.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Kernel-level `srx-sandbox`:** Enforces file, process, and network policy via OS primitives (`Seatbelt`, `Landlock`, `seccomp`), not regex hooks.
* **Zero-trust `Cedar` engine:** Evaluates typed allow, deny, and escalate rules in microseconds with zero Node or Python startup cost.
* **Fail-closed config precedence:** Locks user and org policy above repository files so untrusted repos cannot disable safety gates.
* **Secret proxy isolation:** Keeps API tokens outside model context and injects short-lived credentials only at approved egress hops.
* **Integrated TDD and oracle gates:** Enforces test-first checks and anti-tamper rules inside `srx-verify` across every worker surface.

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
