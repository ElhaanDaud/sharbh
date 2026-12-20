# Cross-Language Agent SDKs

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [OpenAI Agents SDK](https://github.com/openai/openai-agents-python) | [Google ADK](https://github.com/google/adk-python) | [AWS Strands](https://github.com/strands-agents/sdk-python) | [PydanticAI](https://github.com/pydantic/pydantic-ai) | [Claude Agent SDK](https://docs.anthropic.com/en/docs/claude-code/sdk) | [Smolagents](https://github.com/huggingface/smolagents)
* **Access & License:** Open-source, **MIT / Apache-2.0** (Claude Agent SDK packages follow Anthropic commercial/SDK terms)
* **Language / Stack:** **Python / TypeScript / Go**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenAI Agents SDK / Google ADK / AWS Strands / PydanticAI / Smolagents**
<!-- srx:research:start -->
* **Verified Snapshot:** composite `OpenAI Agents SDK / Google ADK v2 / AWS Strands / PydanticAI / Smolagents / Claude Agent SDK` | license `MIT / Apache-2.0` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Bundled runners and eval harnesses (`adk run`, `pytest` evals) execute headless pipelines. |
| **TUI** | None | SDKs target embedded application backends rather than terminal ADE surfaces. |
| **Desktop GUI** | None | Developers build custom UIs around SDK streaming events. |
| **IDE** | Indirect | Used to script custom IDE plugins or coding workflows (notably Claude Agent SDK). |
| **Web** | Partial | Includes local dev web debuggers (`adk web`, OpenTelemetry trace viewers). |
| **Mobile** | None | Cloud-hosted backend APIs serve mobile clients indirectly. |
| **Tablet** | None | Same backend-only model. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **OpenAI Agents SDK primitives:** `Agent`, explicit `Handoffs` via tool calls, three-tier `Guardrails` (input, output, tool), and `Sessions` with tracing hooks.
* **Google ADK (`v2.0+`):** Multi-language Python/Go/TypeScript framework pairing deterministic graph workflows, built-in evaluation suites, and Agent-to-Agent (`A2A`) interoperability.
* **PydanticAI:** FastAPI-native typed dependency injection enforcing schema-validated structured outputs at runtime.
* **Hugging Face `smolagents`:** Code-first tool execution (`CodeAgent`) where the model writes short Python snippets instead of JSON tool-call blobs.
* **Claude Agent SDK:** Packages the `Claude Code` execution harness (`Read`, `Write`, `Edit`, `Bash`, `Grep`, subagents, in-process MCP) for embedding inside apps.

---

## Core Concepts and Technical Mechanisms

* **Explicit handoff graphs (`OpenAI Agents SDK`):** Models multi-agent delegation as typed tool-call transfers rather than implicit black-box routers.
* **Deterministic state-machine workflows (`Google ADK`):** Separates structured control flow (sequential, parallel, loop nodes) from stochastic LLM decision steps.
* **Typed structured outputs (`PydanticAI`):** Validates every LLM output against strict runtime schemas with automatic retry-on-validation-error loops.
* **Programmatic tool calling (`smolagents`):** Cuts multi-turn JSON round-trips by letting models compose tool calls directly in code.
* **Embedded coding harnesses (`Claude Agent SDK`):** Exposes filesystem, grep, bash, and MCP primitives behind one library API.

```mermaid
flowchart LR
    Task["Application Task"] --> Choice{"SDK Pattern"}
    Choice --> Handoff["OpenAI Agents: Handoffs + Guardrails"]
    Choice --> Graph["Google ADK: Graph Workflows + A2A"]
    Choice --> Typed["PydanticAI: Typed DI + Schemas"]
    Choice --> Code["Smolagents: CodeAgent Execution"]
    Choice --> Harness["Claude Agent SDK: File + Shell + MCP"]
```

---

## Empirical Metrics and Benchmarks

* **Idle RSS vs. Rust `srx-agent`:** Python and Node.js SDK runtimes carry interpreter and package overhead; exact comparative RSS against Sharbh's `<40 MB` pure-Rust target remains `Unmeasured`.
* **Token savings of code-first tool calling:** `smolagents` claims fewer turns than JSON tool loops on composite tasks; standardized Sharbh benchmark ratios remain `Unmeasured`.
* **Cold-start latency:** Exact startup timings across Python virtualenvs, Node.js, Go, and native Rust remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed code execution (`CodeAgent`):** Executing LLM-generated Python snippets directly on the host without microVM or OS namespace confinement creates immediate RCE risk.
* **Shell/file tool permissions:** Embedded harnesses (`Claude Agent SDK`) require strict external OS sandboxing and policy gates to block destructive commands or secret exfiltration.
* **Prompt-injection propagation:** Cross-agent `Handoffs` and `A2A` calls can amplify untrusted tool outputs unless provenance taint tracking applies across edges.
* **Dependency sprawl:** Python/npm ecosystems expose large transitive supply chains with weaker compile-time auditing than Sharbh's curated Rust `Cargo.lock`.
* **Missing OS resource governance:** SDKs do not arbitrate host RAM/VRAM across parallel coding agents and compilers.

---

## Architectural Trade-offs and Limitations

* **Interpreted runtime overhead:** Python and TypeScript SDKs cannot embed cleanly inside a zero-dependency sub-16 ms native desktop/TUI binary.
* **No ADE kernel primitives:** None ship built-in CoW Git worktrees, `ChangeId` provenance, `HolisticCheckpoint` manifests, or Refinery merge queues.
* **Scattered security boundaries:** Guardrails rely heavily on prompt-level or secondary-LLM filters instead of deterministic `Cedar` policies and `Landlock`/`seccomp` enforcement.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Explicit handoffs (`OpenAI`), deterministic workflow graphs (`ADK`), strict schema typing (`PydanticAI`), and code-first tool calls (`smolagents`) offer clean, proven patterns.
* Built-in tracing and evaluation runners simplify debugging multi-step agent failures.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust `srx-agent`:** Unifies explicit delegation, Task DAG IR state machines, strict Rust serde/JSON Schema (`llguidance`) outputs, and sandboxed programmatic tool calling (`psychoscript` / `WASI 0.3`) inside one `MIT` Rust runtime (`ADR-0001`, `ADR-0002`, `FF-AGT-002`).
* **Kernel-enforced security instead of prompt guardrails:** Enforces `srx-sandbox` (`Landlock`, `seccompiler`, Seatbelt, optional microVM), `Cedar` policies, and `TrustRank x ActionRisk` taint non-amplification across every tool call and subagent handoff (`ADR-0004`, `ADR-0007`).
* **Native ADE primitives:** Binds agent runs directly to `srx-vcs` `ChangeId` worktrees, `HolisticCheckpoint` rollback manifests, and Refinery sequential integration (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never run unisolated LLM-generated Python snippets (`CodeAgent`) on the host OS.
* Never require Python or Node.js runtimes inside Sharbh's core agent execution loop.
* Never treat prompt-only guardrails as sufficient enforcement for shell, network, or secret boundaries.

---

## Primary Sources

* [openai/openai-agents-python Repository](https://github.com/openai/openai-agents-python)
* [google/adk-python Repository](https://github.com/google/adk-python)
* [pydantic/pydantic-ai Repository](https://github.com/pydantic/pydantic-ai)
* [huggingface/smolagents Repository](https://github.com/huggingface/smolagents)
* [strands-agents/sdk-python Repository](https://github.com/strands-agents/sdk-python)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
