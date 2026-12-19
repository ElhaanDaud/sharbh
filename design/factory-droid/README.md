# Factory Droid

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** **Proprietary** CLI *(distinct from Factory SaaS)*
* **Language / Stack:** Binary CLI
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Factory Droid**

---

## Core Concepts & Technical Mechanisms

`--auto` autonomy tiers and `--only-tools` scoping.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: Binary CLI.
* Licensing & supply-chain posture: **Proprietary** CLI *(distinct from Factory SaaS)*.
* Verdict rationale: Optional external CLI escape hatch only; SaaS platform disqualified in Section 5.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Addresses an external ecosystem, runtime, or specialized target outside Sharbh's core: `--auto` autonomy tiers and `--only-tools` scoping.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Optional external CLI escape hatch only; SaaS platform disqualified in Section 5.
* **Never Sharbh's primary runtime:** Invoked across explicit `MCP`, `ACP`, CLI, HTTP, or `ade-cluster-bridge` boundaries behind `Cedar` authorization, `AgentPolicyGate`, and the host egress proxy.

### Structural Weaknesses Sharbh Refuses to Inherit
* External runtime, license, or SaaS dependencies (**Proprietary** CLI *(distinct from Factory SaaS)*; Binary CLI) remain strictly outside Sharbh's `MIT OR Apache-2.0` core.
* Sharbh keeps solo local workflows operational offline whenever the external target is absent.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
