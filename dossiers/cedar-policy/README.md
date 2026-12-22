# Cedar Policy (`cedar-policy/cedar`)

* **Category:** Section 6. Sandboxing, MicroVMs, Policy & Security
* **Source / Distribution:** [cedar-policy/cedar](https://github.com/cedar-policy/cedar) | [cedarpolicy.com](https://www.cedarpolicy.com)
* **Access & License:** Open-source, **Apache-2.0** (CNCF Sandbox project)
* **Language / Stack:** **Rust** (`cedar-policy` crate, `cedar-policy-core`, `cedar-policy-validator`, `cedar-policy-symcc` SMT/Lean proofs)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cedar-policy/cedar` | SPDX `Apache-2.0` | release `v4.16.0` | stars `1,969` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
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
* **Language `4.7` and `RFC 71` schemas:** Pairs Cedar Language `4.7` with Rust SDK `v4.16.0` (`2026-12-18`), supporting trailing commas in strongly typed schemas.
* **FFI-free typed Rust construction:** Builds entities and requests using typed Rust constructors directly, avoiding `cedar-java` JSON key-confusion (`__entity`, `__extn`) and `toCedarExpr()` string-injection flaws (`CVE-2026-55772`, `CVE-2026-55773`).
* **Cross-target embeddability (`wasm32` + mobile):** Compiles to `wasm32` playgrounds as well as iOS and Android targets alongside the standalone `cedar` validation CLI.
* **Static-to-runtime separation:** Runs heavy SMT/Z3 symbolic proofs (`cedar-policy-symcc`, `cedar-spec` Lean models) offline at policy-load/`srx doctor` time while keeping runtime checks microsecond-fast.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Default-deny, loop-free `forbid`-overrides-`permit` semantics match fail-closed ADE security invariants naturally. | Policy evaluator only — cannot enforce OS isolation, file descriptors, or TLS egress inspection alone. |
| Formal `Lean` models (`cedar-spec`) and SMT/Z3 proofs (`cedar-policy-symcc`) verify invariants statically. | Strongly typed schemas require explicit versioned updates whenever new ADE actions or attributes land. |
| Pure-Rust `Apache-2.0` CNCF Sandbox crate (`v4.16.0`, `1,967` stars) runs in-process with zero GC or sidecar. | Lacks OPA/Rego's Kubernetes admission library ecosystem and HTTP data-fetching built-ins (intentional non-goal). |
| Zero core Rust memory-corruption CVEs; microsecond-scale evaluation on hot tool-call paths. | Type-Aware Partial Evaluation (TPE) remains experimental (IPv4-mapped IPv6 fix landed in `v4.16`). |

| Opportunities | Threats |
| :--- | :--- |
| Wrap `cedar-policy` directly behind `PolicyEngine` in `srx-policy` using typed Rust builders only. | Non-Rust FFI wrappers (`cedar-java`) shipped 2026 type-confusion and policy-injection CVEs (`CVE-2026-55771`..`55773`). |
| Prove ADE safety invariants (`SecretRead` + `NetworkWrite` blocked without `DeclassificationReceipt`) via `Z3`/`cvc5`. | Relying on policy strings built from untrusted text reintroduces `toCedarExpr()`-class injection flaws. |
| Enforce uniform `AgentPolicyGate` decisions across tools, `MCP`, hooks, PTY commands, and egress proxies. | External SMT solvers (`Z3`/`cvc5`) add optional `Interop` setup friction at policy-authoring time. |
| Compile `cedar-policy` to `wasm32` and mobile targets for client-side rule inspection across six surfaces. | Misconfigured overly permissive `permit` rules still allow unsafe actions if schemas omit risk labels. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Make `cedar-policy` (`Apache-2.0`) Sharbh's core `Foundation` `PolicyEngine` inside `srx-policy` (`ADR-0003`, `ADR-0006`).
* **WO (Weaknesses + Opportunities):** Pair `Cedar` deterministically with `srx-sandbox` OS confinement and host egress proxies so policy decisions are unbypassable.
* **ST (Strengths + Threats):** Construct all entities and requests through typed Rust APIs exclusively, banning string-concatenated policies and raw JSON `__entity`/`__extn` maps.
* **WT (Weaknesses + Threats):** Keep experimental TPE off security-critical enforcement paths and run `Z3`/`cvc5` proofs strictly at authoring/`srx doctor` time.

## Competitive Positioning and TCO

| Dimension | Cedar Policy (`v4.16.0`) | Direct Rivals (`opa` / regex allowlists) | Sharbh (`srx-policy` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` CNCF Sandbox crate; \$0 license with zero external sidecar cost. | `opa`: `Apache-2.0` (Go runtime/sidecar). Regex lists: brittle custom code. | `MIT` pure-Rust `srx-policy` wrapping `cedar-policy` in-process. |
| **Idle Footprint** | Zero daemon overhead; microsecond-scale in-process checks (`srx-policy` latency `Unmeasured` until `v0.1.0`). | `opa`: separate Go service or heavy WASM bundle. | Zero extra daemon; embedded directly inside `<50 MB` idle `srxd`. |
| **Offline / Air-Gap** | 100% offline deterministic evaluator (no HTTP built-ins or external fetches). | `opa`: offline possible, external data hooks common. | 100% offline runtime; optional local `Z3`/`cvc5` for invariant proofs. |
| **Extensibility** | `RFC 71` schemas, `cedar` CLI, `cedar-policy-symcc`, `Lean` specs, `wasm32`. | `opa`: Rego modules + K8s Gatekeeper libraries. | Uniform `AgentPolicyGate` covering tools, `MCP`, hooks, PTY, and egress. |
| **Governance / License** | `Apache-2.0` CNCF Sandbox (`cedar-policy/cedar`, `1,967` stars). | `opa`: `Apache-2.0` CNCF Graduated. | `MIT` core repository with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **ADE Security Architect** | Prove mathematically that no policy allows secret exfiltration without human declassification. | Regex allowlists bypass easily; Turing-complete Rego resists complete SMT proofs. | Low: `RFC 71` schemas and `.cedar` files are open CNCF standards. | Pre-verified `Cedar` invariants (`TrustRank`, `ActionRisk`) checked with `Z3`/`cvc5`. |
| **Rust Runtime Engineer** | Evaluate fine-grained authorization checks in-process at microsecond speed with zero sidecar. | Must maintain versioned schemas whenever new actions or context fields ship. | Low: embeds cleanly as one pure-Rust library crate inside `srx-policy`. | Zero-copy typed Rust builders across native tools, `MCP`, hooks, and egress. |
| **Enterprise Policy Auditor** | Inspect readable `permit`/`forbid` rules and test policy changes inside CI before rollout. | Non-Rust FFI wrappers expose JSON confusion risks if untrusted maps pass directly. | Low: `cedar` CLI validates and formats policies cleanly in any CI pipeline. | Automated `srx doctor` static validation + hash-chained `srx-audit` deny logs. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Cedar Policy | Current Mitigation (`v4.16.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Untrusted metadata uses reserved `__entity` / `__extn` keys to forge entity refs (`CVE-2026-55772`). | Patched in `cedar-java`; core Rust exposes typed constructors. | Ban raw untrusted JSON entity maps; build principals via typed Rust structs only. |
| **Tampering** | Unescaped user input concatenated into `toCedarExpr()` injects policy logic (`CVE-2026-55773`). | Patched escaping in `cedar-java`; parameterized requests recommended. | Forbid runtime policy string interpolation; hash-pin loaded policy bundles. |
| **Repudiation** | Denied or allowed tool calls lack tamper-evident provenance linking rule IDs. | Evaluator returns structured diagnostics per decision. | Persist rule ID, entity digest, and decision in hash-chained `srx-audit` WAL. |
| **Information Disclosure** | Overly broad `permit` rule grants `SecretRead` + `NetworkWrite` to tainted agent. | `forbid`-overrides-`permit` + `cedar-policy-symcc` SMT invariant checks. | Prove no exfiltration path exists with `Z3`/`cvc5` before loading repo rules. |
| **Denial of Service** | Unbounded policy evaluation stalls hot tool-call path across parallel agents. | Loop-free, side-effect-free language guarantees bounded execution. | Pre-validate schemas and cap policy bundle sizes inside `srx-policy`. |
| **Elevation of Privilege** | Untrusted repository policy weakens `UserGlobal` security invariants or skips OS jail. | `forbid` rules override `permit` rules regardless of source order. | Immutable `UserGlobal` `forbid` floor cannot be overridden by repo configs; backed by OS jail. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Reserved JSON key type confusion (`CVE-2026-55772`)** | Critical | Low | Untrusted metadata masquerades as privileged entity ref. | Strict Rust type-deserialization failure on reserved keys. | Reject untrusted JSON entity coercion; use typed Rust constructors only. |
| **String-built policy injection (`CVE-2026-55773`)** | Critical | Low | Crafted input injects `permit` clause altering access decisions. | Static lint banning string concatenation into policy parser. | Load static signed `.cedar` files only; bind dynamic values as typed context. |
| **Overly broad `permit` bypasses intended safety rule** | High | Medium | Agent gains excessive file or egress access inside task. | `Z3`/`cvc5` `symcc` counterexample report during `srx doctor`. | Fail-closed load abort; tighten `forbid` invariant and re-verify proof. |
| **Experimental TPE edge case mis-evaluates IPv6** | Medium | Low | Wrong residual policy emitted for IPv4-mapped IPv6 address. | Regression test suite covering IPv6 boundary cases (`v4.16`). | Keep TPE disabled on security-critical paths; evaluate full typed rules. |
| **Schema lag blocks newly added ADE tool action** | Low | High | Valid tool calls denied fail-closed until schema updates. | Structured validator error naming missing action type. | Update versioned `RFC 71` schema alongside new tool definitions in CI. |
| **Policy allows check without OS sandbox backing** | Critical | Medium | Compromised child process bypasses application-level hook. | Runtime startup check verifying `srx-sandbox` active. | Enforce `Tier2OsSandbox` / `Tier1MicroVm` underneath every `AgentPolicyGate`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security architects, Rust runtime engineers, and enterprise policy auditors who need default-deny, loop-free authorization with static SMT/Lean verification instead of ad hoc regex rules. |
| **Positioning & Messaging** | Pure-Rust CNCF Sandbox policy language (`v4.16.0`, Language `4.7`) with `forbid`-overrides-`permit` semantics, `RFC 71` typed schemas, microsecond evaluation, and `cedar-policy-symcc` formal proofs. |
| **Distribution & Acquisition Channels** | GitHub repo (`cedar-policy/cedar`, `1,969` stars), crates.io, `cedar` CLI, `wasm32` playgrounds, Go/Java bindings, VS Code/LSP tooling, and AWS Verified Permissions. |
| **Pricing, Packaging & Monetization** | `Apache-2.0` CNCF Sandbox crate at zero license or sidecar fee. Commercial revenue occurs inside managed AWS Verified Permissions (`Undisclosed` revenue and enterprise terms). |
| **Sales Motion & Adoption Loop** | Developers embed `cedar-policy` in-process with zero daemon setup. Security teams validate `.cedar` files in CI using `cedar` CLI and `Z3`/`cvc5` proofs. |
| **Ecosystem, Partnerships & Moats** | CNCF neutrality, AWS production backing, `cedar-spec` Lean formal models, zero core Rust memory-corruption CVEs, and cross-target `wasm32`/mobile compilation. |
| **Retention, Expansion & Risks** | Typed `RFC 71` schemas and formal proof pipelines anchor adoption. Risks include `cedar-java` FFI CVEs (`CVE-2026-55771` through `55773`), experimental TPE gaps, and smaller admission library breadth than OPA/Rego. |

### Sharbh Counter-GTM Playbook

* **Upstream trust and trait-wrapper attribution:** Adopt `cedar-policy` (`Apache-2.0`) as Sharbh's core `Foundation` behind `PolicyEngine` in `srx-policy` (`ADR-0003`, `ADR-0006`) with full CNCF attribution.
* **Permissive fork and supply-chain hedge:** Construct entities solely through typed Rust builders to eliminate `cedar-java` JSON confusion and `toCedarExpr()` flaws. Pin releases, keep TPE off critical paths, and run optional `Z3`/`cvc5` `Interop` checks at `srx doctor` time.
* **Boundary messaging:** Sharbh wraps `cedar-policy` rather than forking a policy engine prematurely. Sharbh supplies the missing OS jail (`srx-sandbox`) and egress proxy under its `MIT` core.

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
