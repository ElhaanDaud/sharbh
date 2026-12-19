# cedar-policy (Cedar)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Access & License:** CNCF Sandbox (Oct 2025), **Apache-2.0**
* **Language / Stack:** **Rust** (policy language + evaluator)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **`cedar-policy` (Cedar)**

---

## Core Concepts & Technical Mechanisms

Cedar (`cedar-policy`) is a CNCF Sandbox (accepted October 2025) open-source authorization policy language and evaluator implemented in pure Rust (`Apache-2.0`).

* **Default-deny & `forbid`-overrides-`permit`:** Evaluation starts from deny, requires an explicit matching `permit` rule, and guarantees any matching `forbid` rule overrides all permits unconditionally — removing ordering bugs common in ad-hoc approval enums or imperative `if/else` chains.
* **Schema-typed & Z3-verifiable:** Policies validate statically against entity/action schemas and compile into an analyzable slice suitable for **SMT / Z3 formal verification** (checking privilege-escalation reachability, dead rules, or invariant violations before deployment).
* **Zero-network in-process evaluation:** Links directly as a Rust crate inside `ade-daemon`, evaluating principal/action/resource/context tuples in microseconds with zero sidecar daemon, HTTP hop, or GC pause.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Pure **Rust** evaluator linked directly into **`ade-daemon`** (part of the Immutable Trusted Kernel, `<50 MB` idle RSS).
* **Licensing & supply-chain posture:** **Apache-2.0** (CNCF Sandbox, Oct 2025). Pin version in `Cargo.lock`; Z3 formal analysis runs offline/dev-time via `ade-sf-worker` rather than on the hot runtime path.
* **Policy-authoring boundary:** Mistaken policies outside the Z3-checked slice remain a residual risk; teams using enterprise Rego/OPA rules need monotonic deny-wins composition rather than translating complex Rego idioms blindly into Cedar.
* **No arbitrary external I/O during eval:** By design, Cedar forbids network calls inside policy evaluation — callers must pass verified context facts (e.g., `egress_tier`, `trust_rank`, `action_risk`, `voice_confirmed`) cleanly into each request.
* **Verdict rationale:** Linked in `ade-daemon` (zero network/daemon overhead) for unified local and cluster policy evaluation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Replaces fragile approval enums and scattered permission checks with a fast, deterministic, `forbid`-overrides-`permit` engine in pure Rust.
* Enables static schema checking and Z3-backed security proofs over authorization rules across both solo laptops and cluster deployments.

### How Sharbh Outperforms or Uses It
* **Single in-process policy kernel in `ade-daemon`:** Evaluates every sensitive boundary uniformly — `MCP` tool calls (`AgentPolicyGate`), `ACP` permission requests, `Ade::Peer` remote collaboration capabilities, `ade-voice-worker` destructive-command confirmation gates, `ade-cluster-bridge` delegations, and OS egress tier promotions.
* **Monotonic composition with optional enterprise `OPA`:** Composes via strict deny-wins (`cedar_allow AND !cedar_forbid AND opa_allow`), failing closed offline when signed OPA bundles are absent or stale — guaranteeing an external overlay can never weaken local Cedar `forbid` rules.
* **Non-amplification context inputs:** Pairs Cedar evaluation with `TrustRank × ActionRisk` taint tracking and signed scoped declassification receipts so prompt-injected agent memory cannot satisfy high-risk `permit` conditions.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No network-dependent policy sidecar for solo laptops:** Solo local workflows evaluate policies offline in microseconds without running OPA/Envoy/K8s daemons.
* **No fragmented per-feature approval enums:** Unifies UI prompts, voice guards, P2P peers, and agent tool gates under one typed, auditable Cedar schema.
* **No voice-only bypass for destructive rules:** Encodes rule separation explicitly so voice transcripts cannot confirm `Tier 3` destructive or egress-expanding actions without separate confirmation.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 16B, Section 17.1, Section 18.2, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
