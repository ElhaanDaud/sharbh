# Goose

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0** (AAIF)
* **Language / Stack:** **Rust** (`oi-kit` runtime)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Goose** (`block/goose` / `aaif-goose/goose`)

---

## Core Concepts & Technical Mechanisms

85+ LLM providers + local models; **MCP** host + **ACP** server/client; subagents/recipes; template compaction.

---

## Architectural Trade-offs & Limitations

* Stack & runtime profile: **Rust** (`oi-kit` runtime).
* Licensing & supply-chain posture: Open-source, **Apache-2.0** (AAIF).
* Verdict rationale: Candidate single `AgentRuntime` crate (evaluated via ADR against `genai` + `opencode-ai` to ship one HTTP/prompt stack).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as a permissive, non-differentiating building block: 85+ LLM providers + local models; **MCP** host + **ACP** server/client; subagents/recipes; template compaction.

### How Sharbh Outperforms or Uses It
* **Reused directly as a `Foundation`:** Candidate single `AgentRuntime` crate (evaluated via ADR against `genai` + `opencode-ai` to ship one HTTP/prompt stack).
* **Isolated behind Sharbh traits:** Wrapped inside dedicated workspace crate boundaries so upstream API churn, CVEs, or C/FFI build steps never leak into `ade-daemon` or break offline builds.

### Structural Weaknesses Sharbh Refuses to Inherit
* Upstream trade-offs tracked in Section 17 of the landscape matrix (**Rust** (`oi-kit` runtime)).
* Any optional native/C/Zig/weight artifacts remain gated under Section 17.2 non-Cargo SBOM checks.

---

## Cross-References

* [ADE Landscape Matrix](../ade_landscape_matrix.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh_modular_rust_ade.md)
* [Design Directory Index](../INDEX.md)
