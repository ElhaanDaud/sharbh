# Cross-Language Agent SDKs

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [OpenAI Agents SDK](https://github.com/openai/openai-agents-python) | [Google ADK](https://github.com/google/adk-python) | [AWS Strands](https://github.com/strands-agents/sdk-python) | [PydanticAI](https://github.com/pydantic/pydantic-ai) | [Claude Agent SDK](https://docs.anthropic.com/en/docs/claude-code/sdk) | [Smolagents](https://github.com/huggingface/smolagents)
* **Access & License:** Open-source, **MIT / Apache-2.0** (Claude Agent SDK packages follow Anthropic commercial/SDK terms)
* **Language / Stack:** **Python / TypeScript / Go**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenAI Agents SDK / Google ADK / AWS Strands / PydanticAI / Smolagents**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openai/openai-agents-python` | SPDX `MIT` | release `v0.28.0` | stars `31,447` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Bundled runners and eval harnesses (`adk run`, `pytest` evals) run headless pipelines. |
| **TUI** | None | SDKs target embedded application backends rather than terminal ADE surfaces. |
| **Desktop GUI** | None | Developers build custom UIs around SDK streaming events. |
| **IDE** | Partial | Embedded inside custom IDE plugins or coding workflows (notably `Claude Agent SDK`). |
| **Web** | Partial | Ships local dev web debuggers (`adk web`, `OpenTelemetry` trace viewers). |
| **Mobile** | None | Cloud-hosted backend APIs serve mobile clients indirectly. |
| **Tablet** | None | Same backend-only model. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **OpenAI Agents SDK primitives:** `Agent`, explicit `Handoffs` via tool calls, three-tier `Guardrails` (input, output, tool), and `Sessions` with tracing.
* **Google `ADK` (`v2.0+`):** Python/Go/TypeScript framework pairing deterministic graph workflows, eval suites, and `A2A` interop.
* **`PydanticAI`:** FastAPI-native typed dependency injection enforcing schema-validated structured outputs at runtime.
* **Hugging Face `smolagents`:** Code-first execution (`CodeAgent`) where the model writes short Python snippets instead of JSON blobs.
* **`Claude Agent SDK`:** Packages `Claude Code` execution primitives (`Read`, `Write`, `Edit`, `Bash`, `Grep`, subagents, in-process MCP).

---

## Core Concepts & Technical Mechanisms

* **Explicit handoff graphs (`OpenAI Agents SDK`):** Models multi-agent delegation as typed `Handoffs` rather than opaque routers.
* **Deterministic workflows (`Google ADK`):** Separates `sequential`, `parallel`, and `loop` state machines from stochastic LLM steps.
* **Typed structured outputs (`PydanticAI`):** Validates outputs against runtime schemas with automatic retry-on-error loops.
* **Programmatic tool calling (`smolagents`):** Cuts multi-turn `JSON` round-trips via model-written `CodeAgent` snippets.
* **Embedded coding harnesses (`Claude Agent SDK`):** Exposes `Read`, `Write`, `Edit`, `Bash`, `Grep`, and in-process `MCP`.
* **Three-tier `Guardrails`:** Checks input, output, and tool boundaries inside `OpenAI Agents SDK` callbacks.
* **Multi-language `A2A` interop:** Connects `Python`, `Go`, and `TypeScript` agent services across `HTTP`/`JSON-RPC`.
* **Built-in eval & tracing runners:** Ships `adk run`, `adk web`, `pytest` evals, and `OpenTelemetry` trace viewers.
* **Interpreted runtime overhead:** Carries `Python`/`Node.js` interpreter weight incompatible with `<40 MB` native Rust targets.
* **Prompt-level safety limitation:** Relies on soft callbacks instead of kernel `Landlock`/`seccomp` or `Cedar` enforcement.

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

## Release Notes and Feature Evolution

| Framework / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`OpenAI Agents SDK`** | Added `Agent`, `Handoffs`, three-tier `Guardrails`, and `Sessions`. | Standardized minimal typed delegation loops. |
| **`Google ADK v2.0+`** | Expanded across Python/Go/TS with graph workflows, evals, and `A2A`. | Formalized deterministic state-machine + LLM mixing. |
| **`PydanticAI` & `smolagents`** | Validated schema-typed DI and `CodeAgent` programmatic tool calls. | Reduced JSON parse failures and multi-turn chatter. |
| **`Claude Agent SDK`** | Packaged `Claude Code` tools and subagents for embedding. | Accelerated commercial app integration under Anthropic terms. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Primitive | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `OPENAI_API_KEY` / provider env | Process env | Configures backend model auth inside caller Python/Node/Go apps. |
| `adk run` / `adk web` | CLI / local web | Launches headless evals and interactive `OpenTelemetry` debug UIs. |
| `Guardrails` / `Handoffs` | Code-level | Wires runtime validation callbacks and delegation edges. |
| **IDE keybindings** | None | SDKs ship no desktop editor or TUI keymap schemas. |

---

## Developer Workflow Analysis

1. **Choose SDK pattern:** Developer selects `Handoffs`, graph nodes, typed DI, `CodeAgent`, or embedded harness.
2. **Define typed tools/schemas:** Author declares tool signatures and structured output validation models.
3. **Wire tracing & evals:** Team attaches `OpenTelemetry` spans, `adk web`, or `pytest` eval suites.
4. **Add external isolation:** Ops wraps `CodeAgent` or `Bash` tools in external containers or VMs.
5. **Maintain dependency locks:** Team audits transitive Python/npm packages outside Cargo.

---

## Empirical Metrics and Benchmarks

* **Idle RSS vs. `srx-agent`:** Python/Node.js interpreter overhead vs. `<40 MB` pure-Rust `srx-agent` remains `Unmeasured`.
* **`CodeAgent` token savings:** Turn reduction from code-first tool calling vs. JSON loops remains `Unmeasured` inside Sharbh CI.
* **Cold-start latency:** Startup timings across Python venvs, Node.js, Go, and native Rust remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed `CodeAgent` execution:** Running LLM-generated Python snippets directly on the host creates immediate RCE risk.
* **Broad shell/file tool permissions:** Embedded harnesses (`Claude Agent SDK`) need strict external OS confinement and policy gates.
* **Prompt-injection propagation:** `Handoffs` and `A2A` calls amplify untrusted tool outputs unless taint tracking spans edges.
* **Transitive supply-chain sprawl:** Large Python/npm dependency trees widen audit surface compared to curated `Cargo.lock`.
* **No host resource governance:** SDKs do not arbitrate RAM/VRAM across parallel agents and compilers.
* **CVE record:** No composite CVE advisory was confirmed in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Proven patterns (`Handoffs`, graph workflows, typed DI, `CodeAgent`); strong tracing/eval tooling; broad `MIT`/`Apache-2.0` ecosystem. |
| **Weaknesses** | Heavy Python/Node runtimes; unsandboxed `CodeAgent` risk; prompt-level guardrails; no CoW worktrees, `ChangeId`, or `Refinery`. |
| **Opportunities** | Combining all four SDK patterns cleanly inside one native Rust ADE kernel unlocks speed and strong isolation. |
| **Threats** | Native pure-Rust `srx-agent` + `WASI 0.3` + `Cedar` supersedes interpreted SDKs on latency, RSS, and kernel security. |

### Strategic Takeaways

* Adopt explicit delegation, Task DAG graphs, `llguidance` schema constraints, and sandboxed PTC (`psychoscript`/`WASI 0.3`) in `srx-agent`.
* Never embed Python or Node.js runtimes inside Sharbh's core execution loop.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Cross-lang SDKs (`Python`/`TS`/`Go`)** | Mostly `MIT`/`Apache-2.0`; `Claude SDK` vendor terms | Heavy Python/Node stacks (`Unmeasured` RSS); offline via local models | Zero license fee (except vendor terms); high supply-chain/sandbox ops cost |
| **Rust SDKs (`rig`/`adk-rust`)** | `MIT` / `Apache-2.0` (excl. `SAM` codec) | Lean `tokio` libs; still lack ADE kernel | Zero license fee; external pre-1.0 trait churn |
| **Sharbh (`srx-agent` + `srx-kernel`)** | Pure-Rust **`MIT`** ADE runtime | `<40 MB` target; built-in `WASI 0.3` + `Airgap-Local` | Zero license cost; zero Python/Node sidecar |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **AI backend engineer** | Orchestrate typed multi-step agents with clean tracing and evals. | Low switching cost: express graph workflows and tool schemas in `srx-kernel` DAG IR. |
| **Security architect** | Stop `CodeAgent` snippets and `Handoffs` from running unsandboxed. | Strong pull off host Python loops toward `WASI 0.3` + `srx-sandbox` + `TrustRank`. |
| **ADE builder** | Embed agent loops in a single native binary with worktrees and `Refinery`. | High friction bundling Python/Node SDKs; solved natively by `srx-agent`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Cross-Lang SDKs | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | `A2A` / `Handoffs` require caller-written auth between agents. | Enforce `SO_PEERCRED` sockets and signed `ACP v2` tokens in `srxd`. |
| **Tampering** | Untrusted tool outputs propagate across `Handoffs` unchecked. | Enforce `TrustRank x ActionRisk` non-amplification across every edge. |
| **Repudiation** | Tracing spans omit immutable Git `ChangeId` attestations. | Bind agent mutations to `ChangeId` + `HolisticCheckpoint` receipts. |
| **Information Disclosure** | Ambient env keys leak into `CodeAgent` or `Bash` tool calls. | Inject secrets strictly inside the `srx-sandbox` host egress proxy. |
| **Denial of Service** | Unbounded multi-agent handoff loops exhaust token budgets. | Apply Task DAG step caps and 5 SQLite spend circuit breakers. |
| **Elevation of Privilege** | Host-executed `CodeAgent` Python snippets grant arbitrary RCE. | Execute PTC exclusively inside `WASI 0.3` + `Landlock`/`seccomp`/microVM. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **`CodeAgent` snippet escapes to host OS** | Critical | Medium | Sandbox audit | Run PTC inside `WASI 0.3` / `psychoscript` capability sandboxes. |
| **Cross-agent prompt injection amplifies** | High | Medium | `TrustRank` alert | Propagate taint labels across every delegation edge. |
| **Transitive npm/PyPI supply-chain hit** | High | Medium | Lockfile scan | Keep core pure Rust with curated `Cargo.lock` allowlist. |
| **Guardrail prompt bypassed by jailbreak** | High | High | Policy denial | Enforce deterministic `Cedar` rules instead of prompt-only checks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI backend engineers, platform architects, and application teams build multi-step agent pipelines in Python, TypeScript, or Go. Cloud platform buyers align frameworks with OpenAI, Google Cloud, AWS, or Anthropic ecosystems. |
| **Positioning & Messaging** | Each SDK targets one core developer pattern: explicit `Handoffs` and `Guardrails` (`OpenAI`), deterministic `A2A` workflow graphs (`Google ADK v2.0+`), schema-typed DI (`PydanticAI`), programmatic `CodeAgent` loops (`smolagents`), or embedded harness tools (`Claude Agent SDK`). |
| **Distribution & Acquisition Channels** | Distribution runs through PyPI, npm, Go modules, cloud vendor docs, and flagship GitHub repos (`openai/openai-agents-python` at `31,447` stars, `v0.28.0`, `MIT`). Built-in `adk web` debuggers and `OpenTelemetry` viewers speed local setup. |
| **Pricing, Packaging & Monetization** | `OpenAI Agents SDK`, `Google ADK`, `AWS Strands`, `PydanticAI`, and `smolagents` ship free under `MIT` or `Apache-2.0`, while `Claude Agent SDK` follows Anthropic commercial/SDK terms. Revenue flows indirectly to cloud LLM APIs (`Undisclosed` per-SDK enterprise support). |
| **Sales Motion & Adoption Loop** | Engineers install an SDK via pip or npm, set `OPENAI_API_KEY` or provider env vars, and define typed tool schemas with `pytest` evals. Production teams then add external containers or VMs to confine `CodeAgent` and `Bash` tools. |
| **Ecosystem, Partnerships & Moats** | Cloud hyperscaler support (`OpenAI`, `Google`, `AWS`, `Anthropic`), `FastAPI`/`Pydantic` developer inertia, and `OpenTelemetry` integrations build deep language-ecosystem moats. None ship a unified ADE kernel, CoW worktrees, or local merge queues. |
| **Retention, Expansion & Risks** | Retention sticks via Python/TS application glue and vendor-tuned handoff primitives. Risks include unsandboxed `CodeAgent` RCE, prompt-only `Guardrails`, npm/PyPI supply-chain bloat, `TrustRank` taint leaks across `Handoffs`, and heavy interpreter RSS. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Win teams slowed by heavy Python/Node runtimes, npm/PyPI supply-chain audits, and external container ops required to make `CodeAgent` and `Bash` tools safe in production.
* **Migration & proof-of-value motion:** Port `Handoffs`, graph workflows, typed schemas, and programmatic tool calls into `MIT` pure-Rust `srx-agent` and `srx-kernel` (`FF-AGT-002`, `ADR-0001`, `ADR-0002`) that execute `llguidance`, `psychoscript`/`WASI 0.3`, `Cedar`, `TrustRank x ActionRisk`, and `srx-sandbox` (`ADR-0004`, `ADR-0007`) under `<40 MB` RSS.
* **Counter-messaging:** Unify the four proven cross-language SDK patterns inside one single-binary `MIT` Rust ADE with `SO_PEERCRED` `ACP v2` security, `srx-vcs` `ChangeId` worktrees, `HolisticCheckpoint` receipts, and `Refinery` queues (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Explicit handoffs (`OpenAI`), deterministic workflow graphs (`ADK`), strict schema typing (`PydanticAI`), and code-first tool calls (`smolagents`) offer clean, proven patterns.
* Built-in tracing and evaluation runners simplify debugging multi-step agent failures.

### How Sharbh Outperforms or Uses It

* **First-party pure-Rust `srx-agent`:** Unifies explicit delegation, Task DAG IR state machines, strict Rust `serde`/JSON Schema (`llguidance`) outputs, and sandboxed programmatic tool calling (`psychoscript` / `WASI 0.3`) inside one `MIT` Rust runtime (`ADR-0001`, `ADR-0002`, `FF-AGT-002`).
* **Kernel-enforced security instead of prompt guardrails:** Enforces `srx-sandbox` (`Landlock`, `seccompiler`, Seatbelt, optional microVM), `Cedar` policies, and `TrustRank x ActionRisk` taint non-amplification across every tool call and handoff (`ADR-0004`, `ADR-0007`).
* **Native ADE primitives:** Binds agent runs directly to `srx-vcs` `ChangeId` worktrees, `HolisticCheckpoint` rollback manifests, and `Refinery` sequential integration (`ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0008`).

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
