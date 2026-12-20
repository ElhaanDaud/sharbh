# Kiro CLI (AWS)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Kiro CLI (AWS)](https://kiro.dev/cli/)
* **Access & License:** **Proprietary** (AWS)
* **Language / Stack:** Rust / Node.js CLI binary
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kiro CLI**

---

## Core Concepts & Technical Mechanisms

* Delivers terminal coding-agent workflows supporting **ACP** editor integration alongside AWS-specific **MCP** integrations and spec-driven project conventions (aligned with the Kiro IDE ecosystem).

---

## Architectural Trade-offs & Limitations

* **Closed-source AWS product:** Proprietary licensing prevents source auditing, crate reuse, or redistribution inside Sharbh's `MIT` core.
* **Vendor ecosystem coupling:** Ties authentication, cloud workflows, and tooling assumptions to AWS accounts and services rather than offline local-first operation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines **ACP** interoperability with maintained AWS MCP integrations for teams operating heavily on AWS infrastructure.

### How Sharbh Outperforms or Uses It
* **Optional BYO-subscription `Interop` escape hatch only:** Invoked out of process over stdio **ACP** behind `srx-sandbox`, `AgentPolicyGate`, and pinned host egress allowlists — zero proprietary binaries bundled.
* **Native open spec DAGs:** Sharbh clean-room supports `.kiro/specs/` import into its unified pure-Rust **Task DAG IR** (Section 19), giving teams EARS-style spec workflows locally without proprietary AWS lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary, closed-source primary agent runtime coupled to one cloud vendor's subscription model.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 3, 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
