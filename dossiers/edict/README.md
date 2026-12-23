# Edict (`Sowiedu/Edict`)

* **Category:** Section 8D. AI-Specific & LLM-Native Programming Languages
* **Source / Distribution:** [Sowiedu/Edict](https://github.com/Sowiedu/Edict)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** JavaScript compiler and MCP server with no text parser; agents emit JSON ASTs directly; static types, effect checks, contract checks, WASM output
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Edict** (`Sowiedu/Edict`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Sowiedu/Edict` | SPDX `MIT` | release `v1.23.3` | stars `15` | pushed `2026-12-17` | verified `2026-12-22` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Node/JavaScript compiler invoked through CLI or MCP transport. |
| **TUI** | None | No standalone terminal UI. |
| **Desktop GUI** | None | No desktop ADE. |
| **IDE** | Partial | Tool-call workflow via MCP rather than text LSP. |
| **Web** | None | No hosted IDE verified. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **MCP-native AST submission:** Agents send JSON AST payloads straight through MCP tool calls instead of text files.
* **No parser or text syntax:** Removes lexer, grammar ambiguity, and format stages entirely.
* **WASM compilation target:** Emits WebAssembly modules suitable for sandboxed guest runs.
* **Effect and contract checks:** Runs static type, effect, and contract validation before WASM output.

---

## Core Concepts and Technical Mechanisms

`Edict` (`Sowiedu/Edict`, `MIT`, `v1.23.3`) pairs an MCP tool interface with a parserless JSON-AST compiler that checks types, effects, and contracts before WASM output.

* **Parserless MCP submission:** Coding agents submit structured `JSON` AST payloads directly over `MCP` tool calls without text lexers or parsers.
* **Grammar-free syntax avoidance:** `Edict` removes text syntax files so agents never emit syntax-parse errors over `MCP`.
* **Static type soundness:** Validates type rules across the submitted `JSON` AST before any `WebAssembly` codegen stage runs.
* **Explicit effect rows:** Tracks side-effect tags statically at compile time, echoing `! {Effects}` annotations in `Shulni`.
* **Pre-codegen contract gates:** Verifies declared preconditions and postconditions on each module before emitting `WASM` output.
* **Portable WASM codegen:** Emits standalone `.wasm` guest modules compatible with `WASI` capability sandboxes.
* **JavaScript compiler host:** Runs the compiler and `MCP` server on `Node` and `npm`, outside Sharbh's pure-Rust `srxd` daemon.
* **Sandboxed guest execution:** Executes emitted `.wasm` modules inside `srx-wasm` (`wasmtime 48.0.x`) under strict `fuel` and linear-memory limits.
* **Zero ambient host mounts:** Denies default directory, network, and environment access inside `srx-wasm` capability walls and `srx-sandbox`.
* **Tool call provenance:** Records signed program digests in `srx-store` and pairs checks with blind `srx-oracle` tests and `srx-verify`.
* **Syntactic-camp peer alignment:** Shares the `agentlanguages.dev` AI-native language cohort alongside `X07` and `ilo` under `MIT` (`v1.23.3`).
* **Track B differentiation:** Unlike parserless `Edict`, `Shulni` (`srx-sn`) keeps auditable `.sn` text files, `edit-CAS` (`G15`), `llguidance` (`G2`), and `SN-INV-01` PQC (`ADR-0009`, `ADR-0010`).

```mermaid
flowchart LR
  Agent["Coding Agent"] --> Mcp["MCP Tool Call (JSON AST)"]
  Mcp --> Check["Edict JS Type, Effect, and Contract Checker"]
  Check --> Wasm["WebAssembly Module"]
  Wasm --> Host["Sharbh srx-wasm (fuel and Memory Caps)"]
```

---

## Release Notes and Feature Evolution

* **`v1.23.3` (`15` stars, pushed `2026-12-17`):** Active `MIT` JavaScript compiler with MCP transport, effect checks, contracts, and WASM output.
* **Sharbh intake status (verified `2026-12-22`):** Optional `WASI`/`WASM` guest **`Interop`** inside `srx-wasm`; no JS runtime enters `srxd`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Mechanism | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| MCP JSON-AST tool | Transport | Submits typed AST directly | Optional external MCP server |
| Effect tags | Language | Explicit side-effect flags | Mirrors `Shulni` `! {Effects}` |
| WASM backend | Codegen | Emits sandboxed guest module | Runs inside `srx-wasm` (`fuel` cap) |
| Contract checks | Verifier | Static contract gates | Compare with `srx-verify` Tier 2 |

---

## Developer Workflow Analysis

1. **Connect MCP tool:** Agent connects to an external `Edict` MCP server outside `srxd`.
2. **Submit JSON AST:** Agent sends structured AST payloads via tool calls.
3. **Validate effects and contracts:** Compiler rejects type, effect, or contract violations.
4. **Emit WASM:** Valid modules compile down to WebAssembly.
5. **Run sandboxed:** Execute emitted WASM inside `srx-wasm` with strict `fuel` and memory limits.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `15` GitHub stars, release `v1.23.3`, pushed `2026-12-17`, license `MIT`.
* **Runtime footprint:** JavaScript/Node MCP host footprint is `Unmeasured` by Sharbh.
* **WASM perf:** Output speed and size versus `Shulni` ISO C11 are `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **JavaScript runtime attack surface:** Requires a Node/JS host process plus npm dependencies.
* **Textless review friction:** JSON AST tool calls hide logic from standard Git PR review flows.
* **Small ecosystem:** `15` stars limits independent security review and library breadth.
* **Unmetered WASM hazard:** Emitted WASM still needs `wasmtime` `fuel` and memory caps in `srx-wasm`.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v1.23.3` as of `2026-12-22`.

---

## Architectural Trade-offs and Limitations

* **Zero syntax errors vs. human auditability:** JSON tool calls stop parse errors yet complicate code review and diffs.
* **MCP coupling vs. offline standalone CLI:** Depends on an MCP host session rather than direct C11/MCU compilation.
* **JS host vs. Misery Floor:** Node runtime violates Sharbh's `<= 32 MiB` SBC idle RSS target.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `MIT` license; active `v1.23.3` cadence; combines MCP AST submission with effects, contracts, and WASM output. |
| **Weaknesses** | JavaScript host runtime; `15` stars; textless source hinders human PR review; no MCU/PQC target. |
| **Opportunities** | Execute `Edict` WASM guests safely inside `srx-wasm` under `fuel` and memory limits. |
| **Threats** | Pulls Node/npm supply-chain risk if placed inside core ADE paths. |

### Strategic Takeaways

* **SO:** Run optional `Edict`-compiled WASM modules inside `srx-wasm` with zero ambient host permissions.
* **WO:** Keep `Shulni` text-backed and pure Rust while Sharbh adopts MCP-friendly `edit-CAS` tool schemas (`G15`).
* **ST:** Isolate external JavaScript MCP servers behind `srx-sandbox` and `AgentPolicyGate`.
* **WT:** Never link Node/JS runtimes or parserless-only storage into Track A or Track B core.

---

## Competitive Positioning and TCO

| Dimension | `Edict` (`MIT` `Interop`) | `Shulni` (`MIT` Track B) | `Sharbh srx-wasm` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) | `MIT` (`$0`) | `MIT` (`$0`) | Clean `MIT` core |
| **Compiler Host** | JavaScript / Node | Pure Rust (`srx-sn`) | `wasmtime 48.0.x` LTS | Zero JS in core |
| **Input Interface** | MCP JSON AST | Canonical `.sn` + `edit-CAS` | Compiled `.wasm` | Auditable + strict |
| **PQC / MCU** | None documented | `SN-INV-01` + `RP2350` | Host-sandboxed only | First-class PQC |
| **Sharbh Status** | Optional `WASM` guest | Long-term Track B | Built-in `fuel` host | Safe isolation |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **MCP Tool Author** | Submit verified code via tools. | Raw text edits break syntax. | High lock-in to MCP JSON AST. | `edit-CAS` + `.sn`. |
| **Sandbox Operator** | Run agent-written WASM safely. | Unmetered guests hang host. | Zero; run in `srx-wasm`. | `fuel` + memory cap. |
| **Embedded Architect** | Deploy to bare-metal MCU. | JS/WASM host too large. | Low; keep external. | Strict ISO C11. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue MCP server mimics `Edict`. | Explicit server config. | Pin binary digest and policy grant. |
| **Tampering** | Malicious JSON AST alters logic. | Static type and effect checks. | Pair with blind `srx-oracle` tests. |
| **Repudiation** | Disputed tool-submitted program. | MCP call log. | Persist signed digest in `srx-store`. |
| **Information Disclosure** | Guest WASM reads host secrets. | `wasmtime` capability wall. | Zero default dir or env mounts. |
| **Denial of Service** | Infinite loop or heap growth in WASM. | `srx-wasm` `fuel` + mem cap. | Abort cleanly on exhaustion. |
| **Elevation of Privilege** | npm dependency compromise in JS host. | External process boundary. | Isolate inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unmetered WASM hang** | High | Medium | Worker stall | `srx-wasm` `fuel` trap | Terminate guest cleanly. |
| **Opaque AST review miss** | High | Medium | Bug ships | Contract + oracle checks | Require human text review. |
| **MCP schema mismatch** | Medium | High | Tool call rejected | Schema validation | Update pinned MCP version. |
| **Node runtime absent** | Low | Medium | Server fails start | `srx doctor` probe | Disable optional target. |
| **Supply-chain npm drift** | High | Low | Host compromise | Sandbox isolation | Avoid npm inside core ADE. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | MCP tool authors, agent-harness builders, and WASM sandbox operators who want zero syntax-parse errors during automated edits. |
| **Positioning & Messaging** | Pairs a parserless JSON-AST compiler with an MCP server so agents emit typed, effect-checked, contract-checked WASM modules directly. |
| **Distribution & Acquisition Channels** | Distributed as open-source JavaScript CLI and MCP server at `Sowiedu/Edict` (`15` stars, `v1.23.3`, pushed `2026-12-17`) and indexed on `agentlanguages.dev`. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source package (`$0`). Commercial pricing, hosted plans, and revenue are `Undisclosed` (none verified). |
| **Sales Motion & Adoption Loop** | Self-serve PLG setup through MCP server wiring into existing coding agents. No enterprise procurement or SSO layer is verified. |
| **Ecosystem, Partnerships & Moats** | Ties into MCP tool transport and portable WebAssembly outputs, alongside syntactic-camp peers `X07` and `ilo`. |
| **Retention, Expansion & Risks** | Small `15`-star contributor base, Node/npm supply-chain surface, and opaque JSON-AST Git PR reviews limit enterprise expansion. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat `Edict`-compiled `.wasm` outputs as optional sandboxed guests executed via `srx-wasm` (`wasmtime 48.0.x`) with strict `fuel` and memory limits.
* **Zero-lock-in land-and-expand path:** Let MCP-centric teams run `Edict` outputs safely inside `srx-sandbox`, then move security-critical modules to readable canonical `.sn` files with `edit-CAS` handles (`G15`) under `MIT` core.
* **Boundary messaging:** Keep JavaScript and Node compiler hosts outside `srxd` (`ADR-0009`), and preserve human-readable Git diff review for policy and `SN-INV-01` PQC code (`ADR-0010`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proves that MCP tool calls can carry typed, effect-checked, contract-checked AST payloads directly to a WASM compiler.
* Ships under the permissive `MIT` license with steady `v1.23.3` iteration.
* Pairs naturally with capability-bounded `wasmtime` execution.

### How Sharbh Outperforms or Uses It

* **Optional `WASM` guest (`Interop`):** Executes `Edict` outputs inside `srx-wasm` with `fuel` and memory limits; JavaScript stays completely outside `srxd` (`ADR-0009`).
* **Auditable Track B (`Shulni`):** Combines strict static types, effect rows, and contracts with human-readable canonical `.sn` files, `llguidance` EBNF constraints (`G2`), `edit-CAS` handles (`G15`), and `SN-INV-01` PQC opacity (`ADR-0010`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No JavaScript/Node compiler runtime inside Sharbh core crates.
* No parserless-only storage format that removes human Git diff review.
* No unmetered WASM execution without `fuel` and linear-memory caps.

---

## Primary Sources

* [Sowiedu/Edict GitHub repository](https://github.com/Sowiedu/Edict)
* [Sowiedu/Edict Releases](https://github.com/Sowiedu/Edict/releases)
* [Sowiedu/Edict Issues](https://github.com/Sowiedu/Edict/issues)
* [Sowiedu/Edict Repository README](https://github.com/Sowiedu/Edict/blob/main/README.md)
* [agentlanguages.dev catalog](https://agentlanguages.dev/)

---

## Cross-References

* [Zero Dossier](../zerolang/README.md), [X07 Dossier](../x07/README.md), [ilo Dossier](../ilo/README.md), [Fire Dossier](../fire/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8D)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
