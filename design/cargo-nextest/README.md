# cargo-nextest

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Access & License:** **MIT OR Apache-2.0**
* **Language / Stack:** **Rust** Cargo subcommand
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`cargo-nextest`** (`nextest-rs/nextest`)

---

## Core Concepts & Technical Mechanisms

Process-per-test isolated runner, retries, timeouts, **JUnit XML**, `archive` (doctests still need `cargo test --doc`).

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** Cargo subcommand.
* Licensing & supply-chain posture: **MIT OR Apache-2.0**.
* Verdict rationale: Default external parallel test runner in Tier 0/1 lanes and Refinery.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: Process-per-test isolated runner, retries, timeouts, **JUnit XML**, `archive` (doctests still need `cargo test --doc`).

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Default external parallel test runner in Tier 0/1 lanes and Refinery.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**MIT OR Apache-2.0**; **Rust** Cargo subcommand) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
