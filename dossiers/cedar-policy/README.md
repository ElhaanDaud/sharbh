# Cedar Policy (`cedar-policy/cedar`)

* **Category:** Section 6. Sandboxing, MicroVMs, Policy & Security
* **Source / Distribution:** [cedar-policy/cedar](https://github.com/cedar-policy/cedar) | [cedarpolicy.com](https://www.cedarpolicy.com)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Sandbox project)
* **Language / Stack:** **Rust** (`cedar-policy` crate, `cedar-policy-core`, `cedar-policy-validator`, `cedar-policy-symcc` SMT/Lean proofs)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cedar-policy/cedar` | SPDX `Apache-2.0` | release `v4.16.0` | stars `1,967` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cedar` CLI validates schemas, formats policies, runs authorization checks, and invokes analysis. |
| **TUI** | None | Embeddable policy engine library and validation CLI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | Partial | VS Code extension and LSP tooling provide syntax highlighting and schema diagnostics. |
| **Web** | Library | Compiles to `wasm32` for client-side policy validation in browser playgrounds. |
| **Mobile** | Library | Pure Rust crate embeds cleanly across iOS and Android targets. |
| **Tablet** | None | Library only. |
| **TV** | None | Library only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Language vs. SDK versions:** Cedar Language `4.7` pairs with Rust SDK `v4.16.0` (`2026-12-18`), supporting RFC 71 trailing commas in schemas.
* **Type-Aware Partial Evaluation (TPE):** Experimental TPE generates residual policies when only partial entity/context attributes are known ahead of runtime.
* **Formal proof companion:** `cedar-spec` ships Lean formal models and SMT/Z3 symbolic compilation (`cedar-policy-symcc`) for static policy invariant proofs.
* **Multi-language FFI wrappers:** Ships Go and Java (`cedar-java`) bindings over the Rust core.

---

## Core Concepts and Technical Mechanisms

* **Default-deny `forbid`-overrides-`permit` semantics:** Evaluates every matching `permit` and `forbid` rule deterministically. One matching `forbid` rule overrides any number of `permit` rules — matching fail-closed ADE security invariants naturally.
* **Strongly typed schema validation:** Validates entity hierarchies, action groups, and context attributes statically before policies reach production, catching typoed resource names or type errors at compile/load time.
* **Bounded, loop-free evaluation:** Omits Turing-complete loops and arbitrary I/O side effects (unlike general-purpose policy languages), guaranteeing predictable low-latency evaluation per tool call.
* **Automated reasoning (`Lean` + `SMT` / `Z3`):** Translates policies and schemas into SMT-LIB formulas to prove safety properties formally (for example, proving no rule grants `SecretRead` + `NetworkWrite` without a `DeclassificationReceipt`).
* **Type-Aware Partial Evaluation (TPE):** Evaluates static authorization slices once and emits minimized residual policies (fixing IPv4-mapped IPv6 edge cases in `v4.16`).
* **Zero runtime external dependencies:** Pure-Rust engine compiles cleanly into `srx-policy` with zero daemon, HTTP sidecar, or garbage collector overhead.

```mermaid
flowchart LR
    Req["Action Request (Principal, Action, Resource, Context)"] --> Engine["cedar-policy Evaluator (Rust)"]
    Policies["Policies (permit / forbid)"] --> Engine
    Schema["Cedar Schema (RFC 71)"] --> Val["Static Validator"]
    Val --> Engine
    Policies --> Sym["SymCC / Z3 / Lean Proofs"]
    Engine --> Dec["Allow / Deny + Diagnostics"]
```

---

## Release Notes and Feature Evolution

* **Cedar Language `4.7` and Rust SDK `v4.16.0` (`pushed 2026-12-18`, `1,967` stars, `Apache-2.0`):** Adds `RFC 71` trailing commas in schemas and fixes IPv4-mapped IPv6 edge cases inside experimental Type-Aware Partial Evaluation (TPE).
* **2026 `cedar-java` FFI fixes:** Patched `CVE-2026-55771` (`EntityIdentifier.equals()`), `CVE-2026-55772` (reserved `__entity`/`__extn` JSON key confusion), and `CVE-2026-55773` (`toCedarExpr()` injection) in `2.3.6`, `3.4.1`, and `4.9+`; core Rust retained zero memory-corruption CVEs.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Crate / Tool / Rule | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **CLI tooling** | `cedar` CLI | Validates schemas, formats policies, runs checks, invokes analysis | Called in `srx doctor` / CI policy checks |
| **Evaluation semantics** | `permit` / `forbid` | Default-deny, loop-free, `forbid`-overrides-`permit` | Core `PolicyEngine` invariant |
| **Schema contract** | `RFC 71` Cedar Schema | Strongly typed entities, actions, and context attributes | `.srx/policy/` versioned schema |
| **Formal verification** | `cedar-policy-symcc`, `cedar-spec` | Lean models and SMT/Z3 symbolic proofs | Optional `Z3`/`cvc5` (`Interop`) gate |
| **Partial evaluation** | TPE (experimental) | Generates residual policies when partial context is known | Pre-flight static policy slicing |
| **FFI boundary rule** | Typed Rust constructors only | Bans string-built policies and raw JSON `__entity`/`__extn` maps | Enforced inside `srx-policy` |

---

## Developer Workflow Analysis

1. **Schema and policy authoring:** Engineer writes strongly typed `RFC 71` entity/action schemas alongside default-deny `permit` and `forbid` rules.
2. **Static validation:** Engineer runs `cedar` CLI to catch typoed resource names or type mismatches before deployment.
3. **Symbolic invariant proof:** Policy pipeline invokes `cedar-policy-symcc` with `Z3` or `cvc5` to prove no rule allows `SecretRead` plus `NetworkWrite` without a `DeclassificationReceipt`.
4. **Hot-path enforcement:** `srx-policy` evaluates typed Rust requests in-process on every tool, MCP, PTY, and egress call and logs structured deny diagnostics.

---

## Empirical Metrics and Benchmarks

* **Latency class:** Purpose-built for real-time microsecond-scale authorization checks inside hot request paths without GC pauses or IPC hops.
* **Adoption:** `1,967` GitHub stars (`cedar-policy/cedar`, `v4.16.0`, pushed `2026-12-18`); powers AWS Verified Permissions and CNCF authorization workloads.
* **Exact Sharbh gate latency:** End-to-end `AgentPolicyGate` latency including `Z3` pre-flight check timings remains `Unmeasured` until `srx-policy` lands in `v0.1.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Pure in-process policy evaluator with zero filesystem or network I/O. Security relies on callers constructing typed entities/requests safely and never interpolating untrusted text into policy strings.
* **Disclosed CVEs (2026 — `cedar-java` FFI wrapper only):**
  * **`CVE-2026-55772` (Type confusion):** Reserved JSON keys (`__entity`, `__extn`) inside `CedarMap` built from caller metadata could masquerade as entity refs across FFI (patched in `cedar-java` `2.3.6`, `3.4.1`, `4.9+`).
  * **`CVE-2026-55773` (Policy injection):** Unescaped `"` or `\` in `toCedarExpr()` allowed expression injection when building policy strings from user input.
  * **`CVE-2026-55771`:** Inverted equality logic in `EntityIdentifier.equals()`.
  * *Core Rust engine:* Zero memory-corruption CVEs disclosed as of `2026-12-20`.
* **No built-in HTTP/Rego ecosystem (pain point):** Users migrating from OPA/Rego miss existing Kubernetes admission libraries and HTTP data-fetching built-ins (intentional non-goal for determinism).
* **TPE maturity (pain point):** Type-Aware Partial Evaluation remains experimental and required IPv4-mapped IPv6 fixes in `v4.16`.

---

## Architectural Trade-offs and Limitations

* **Policy-only scope:** Evaluates authorization decisions only; cannot enforce OS isolation, file descriptors, or egress TLS inspection by itself.
* **Static schema maintenance:** Strongly typed schemas require explicit versioned updates whenever new ADE tool actions or attributes land.
* **FFI serialization hazards:** Non-Rust wrappers show how raw JSON key confusion (`__entity` / `__extn`) can bypass type guarantees if callers skip typed Rust builders (`CVE-2026-55772`).
* **External solver dependency for proofs:** Static invariant proofs require an external SMT solver (`Z3` or `cvc5` via `Interop`) at policy-authoring/doctor time, not on the hot runtime path.

---

## How Sharbh Surpasses or Uses This

### What Makes Cedar Effective Today

* `forbid`-overrides-`permit`, fail-closed defaults, typed schemas, and formal `Lean`/`SMT` verification fit safety-critical agent tool gating better than Turing-complete scripting rules.
* Pure-Rust `Apache-2.0` crate runs in-process with zero GC or sidecar overhead.

### How Sharbh Outperforms or Uses It

* **Core `Foundation` behind `PolicyEngine` (`srx-policy`):** Wraps `cedar-policy` directly in pure Rust (`ADR-0003`, `ADR-0006`) using strongly typed Rust entity constructors — eliminating JSON string-building and FFI key-confusion classes (`CVE-2026-55772` / `CVE-2026-55773`).
* **Formal ADE invariant checks:** Pairs `cedar-policy` with optional `Z3`/`cvc5` verification (`Interop`) to prove `TrustRank`, `ActionRisk`, `SecretRead`, and `DeclassificationReceipt` invariants before loading untrusted repo rules.
* **Uniform `AgentPolicyGate`:** Enforces identical `Cedar` decisions across native tools, MCP servers, command hooks, PTY commands, and egress proxy requests. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Building policy expressions by concatenating unescaped user strings (`toCedarExpr()` antipattern).
* Passing untrusted JSON maps directly across FFI with reserved `__entity` / `__extn` keys.
* Running policy checks without backing OS isolation (`srx-sandbox`).

---

## Primary Sources

* [Cedar GitHub Repository](https://github.com/cedar-policy/cedar)
* [Cedar Official Site](https://www.cedarpolicy.com)
* [Cedar Releases (`v4.16.0`)](https://github.com/cedar-policy/cedar/releases)
* [CedarJava Security Advisories](https://github.com/cedar-policy/cedar-java/security/advisories)

---

## Cross-References

* [OPA Dossier](../opa/README.md)
* [Z3 SMT Solver Dossier](../z3-smt-solver/README.md)
* [Firecracker Dossier](../firecracker/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
