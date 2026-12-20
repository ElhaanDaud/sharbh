# Agent Pre-Execution Guardrails

* **Category:** Section 6. Security, Vulnerability and Code-Review Agentic Harnesses
* **Cluster Scope:** 4 pre-execution policy hooks, TDD guards, and fail-closed agent firewalls
* **Access & License:** Permissive (`MIT`) and unstated licenses; see table
* **Language / Stack:** TypeScript hook runners, Python policy firewalls, and agent CLI interceptors
* **Sharbh Verdict:** **Supersede**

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

---

## Core Concepts and Technical Mechanisms

This cluster groups four runtime guardrails that block unsafe tool calls before execution. Their interception models guide Sharbh's native `srx-sandbox` and `Cedar` policy engine.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **cc-safety-net** | `kenryu42/cc-safety-net` | `MIT` | TypeScript | Intercepts tool calls to block destructive Git commands and secret reads. | `topic-coding-agent.json` |
| **tdd-guard** | `nizos/tdd-guard` | `MIT` | TypeScript | Watches file edits through hooks and blocks changes that break TDD order. | `awesome-claude-code.md`, `topic-agentic-coding.json` |
| **Prismor** | `prismorsec/prismor` | Unstated | Policy Hook | Evaluates each tool call against policy and hides secrets from model context. | `awesome-agent-orchestrators.md` |
| **superagent** | `sanflow10/superagent` | `MIT` | Python | Applies fail-closed allow, deny, or escalate verdicts with an OS sandbox log. | `topic-agent-orchestrator.json` |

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

## Cross-References

* [Cedar Policy Dossier](../cedar-policy/README.md)
* [OPA Dossier](../opa/README.md)
* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Sandbox Specification](../../specs/sandbox.md)
* [Sandbox ADR](../../adr/sandbox.md)
* [ADE Landscape Matrix](../landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
